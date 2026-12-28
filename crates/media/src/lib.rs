//! Plays a media file held in memory: a thread decodes it, sends the sound to
//! PulseAudio and offers each picture when its time comes.

mod pulse;

/// Set when sound had to be thrown away for want of a PulseAudio server.
pub static NO_SOUND: AtomicBool = AtomicBool::new(false);

use std::collections::VecDeque;
use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, RecvTimeoutError, Sender, TrySendError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn media_open(data: *const u8, size: usize) -> *mut c_void;
    fn media_close(media: *mut c_void);
    fn media_info(media: *const c_void, width: *mut c_int, height: *mut c_int, duration: *mut f64);
    fn media_next(
        media: *mut c_void, out: *mut *const u8, len: *mut c_int,
        width: *mut c_int, height: *mut c_int, pts: *mut f64,
    ) -> c_int;
    fn media_seek(media: *mut c_void, to: f64) -> c_int;
}

enum Piece {
    Picture(Picture, f64),
    Sound(Vec<u8>),
    End,
}

/// The decoder over a file it owns.
struct Decoder {
    handle: *mut c_void,
    /// Read by the C side for as long as `handle` lives.
    _data: Vec<u8>,
}

impl Decoder {
    fn open(data: Vec<u8>) -> Option<Self> {
        // SAFETY: the bytes stay where they are, owned by the result.
        let handle = unsafe { media_open(data.as_ptr(), data.len()) };
        (!handle.is_null()).then(|| Self { handle, _data: data })
    }

    fn info(&self) -> (u32, u32, f64) {
        let (mut width, mut height, mut duration) = (0, 0, 0.0);
        // SAFETY: the handle is open.
        unsafe { media_info(self.handle, &mut width, &mut height, &mut duration) };
        (width.max(0) as u32, height.max(0) as u32, duration)
    }

    fn next(&mut self) -> Piece {
        let (mut out, mut len, mut width, mut height, mut pts) = (std::ptr::null(), 0, 0, 0, 0.0);
        // SAFETY: the handle is open; what `out` points at is copied at once.
        unsafe {
            match media_next(self.handle, &mut out, &mut len, &mut width, &mut height, &mut pts) {
                1 => {
                    let rgba = std::slice::from_raw_parts(out, len as usize).to_vec();
                    Piece::Picture(Picture { width: width as u32, height: height as u32, rgba }, pts)
                }
                2 => Piece::Sound(std::slice::from_raw_parts(out, len as usize).to_vec()),
                _ => Piece::End,
            }
        }
    }

    fn seek(&mut self, to: f64) {
        // SAFETY: the handle is open.
        unsafe { media_seek(self.handle, to) };
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: opened in `open` and closed only here.
        unsafe { media_close(self.handle) };
    }
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What a page may ask of a player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Seek(f64),
    Muted(bool),
    Loop(bool),
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Status {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub position: f64,
    pub paused: bool,
    pub ended: bool,
}

#[derive(Default)]
struct Shared {
    picture: Option<Picture>,
    status: Status,
}

/// A handle to the playing thread; dropping it stops the playing.
pub struct Player {
    commands: Sender<Command>,
    shared: Arc<Mutex<Shared>>,
}

impl Player {
    /// `None` when the bytes are nothing this can play. Starts paused, showing
    /// the first picture. `wake` is called, from another thread, on every change.
    pub fn new(data: Vec<u8>, wake: impl Fn() + Send + 'static) -> Option<Self> {
        let decoder = Decoder::open(data)?;
        let (width, height, duration) = decoder.info();
        let status = Status { width, height, duration, paused: true, ..Status::default() };
        let shared = Arc::new(Mutex::new(Shared { picture: None, status }));
        let (commands, inbox) = channel();
        let seen = shared.clone();
        // A raw pointer keeps `Decoder` from moving between threads by itself;
        // it is only ever used on the thread it is handed to.
        struct Handed(Decoder);
        unsafe impl Send for Handed {}
        let handed = Handed(decoder);
        thread::Builder::new()
            .name("media".to_owned())
            .spawn(move || {
                let handed = handed;
                play(handed.0, inbox, seen, wake)
            })
            .ok()?;
        Some(Self { commands, shared })
    }

    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }

    pub fn status(&self) -> Status {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner).status
    }

    /// The picture due now, once.
    pub fn take_picture(&self) -> Option<Picture> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner).picture.take()
    }
}

/// Sound is written by its own thread, so a full queue never holds up pictures.
fn speaker() -> std::sync::mpsc::SyncSender<(u32, Vec<u8>)> {
    let (sender, receiver) = sync_channel::<(u32, Vec<u8>)>(32);
    let _ = thread::Builder::new().name("sound".to_owned()).spawn(move || {
        let Some(output) = pulse::Output::open() else {
            NO_SOUND.store(true, Ordering::Relaxed);
            // No server: swallow the sound at the speed it would have played.
            for (_, samples) in receiver {
                thread::sleep(Duration::from_secs_f64(samples.len() as f64 / (48000.0 * 4.0)));
            }
            return;
        };
        let mut current = 0;
        for (generation, samples) in receiver {
            if generation != current {
                output.flush();
                current = generation;
            }
            if !output.write(&samples) {
                break;
            }
        }
    });
    sender
}

fn play(mut decoder: Decoder, inbox: Receiver<Command>, shared: Arc<Mutex<Shared>>, wake: impl Fn()) {
    let speaker = speaker();
    let mut pictures: VecDeque<(Picture, f64)> = VecDeque::new();
    let mut sounds: VecDeque<Vec<u8>> = VecDeque::new();
    // Where playing was last started from, and when.
    let mut base = 0.0;
    let mut since: Option<Instant> = None;
    let (mut muted, mut repeat, mut finished) = (false, false, false);
    let mut generation = 0;
    // A first picture is owed, also when paused.
    let mut owed = true;
    let mut reported = 0.0;
    let duration = shared.lock().unwrap_or_else(PoisonError::into_inner).status.duration;
    loop {
        let clock = base + since.map_or(0.0, |at| at.elapsed().as_secs_f64());

        // Keep a little decoded ahead.
        let wanted = since.is_some() || owed;
        if wanted && !finished && pictures.len() < 4 && sounds.len() < 64 {
            match decoder.next() {
                Piece::Picture(picture, pts) => pictures.push_back((picture, pts)),
                Piece::Sound(samples) => sounds.push_back(samples),
                Piece::End => finished = true,
            }
        }
        if since.is_some() {
            while let Some(samples) = sounds.pop_front() {
                let samples = if muted { vec![0; samples.len()] } else { samples };
                match speaker.try_send((generation, samples)) {
                    Ok(()) => {}
                    Err(TrySendError::Full((_, samples))) => {
                        sounds.push_front(samples);
                        break;
                    }
                    Err(TrySendError::Disconnected(_)) => break,
                }
            }
        }

        // Show what is due; when behind, only the newest.
        let mut due = None;
        while pictures.front().is_some_and(|(_, pts)| owed || *pts <= clock) {
            due = pictures.pop_front();
            if owed {
                owed = false;
                break;
            }
        }
        let ended = finished && pictures.is_empty() && sounds.is_empty() && (duration <= 0.0 || clock >= duration - 0.05);
        if ended && since.is_some() {
            if repeat {
                decoder.seek(0.0);
                (base, finished) = (0.0, false);
                since = Some(Instant::now());
                continue;
            }
            base = if duration > 0.0 { duration } else { clock };
            since = None;
        }

        let position = if since.is_some() { clock.min(duration.max(0.0)) } else { base };
        let changed = {
            let mut state = shared.lock().unwrap_or_else(PoisonError::into_inner);
            let status = &mut state.status;
            let flags = (since.is_none(), ended);
            let changed = due.is_some()
                || (status.paused, status.ended) != flags
                || (position - reported).abs() >= 0.25;
            (status.paused, status.ended) = flags;
            status.position = position;
            if let Some((picture, _)) = due {
                state.picture = Some(picture);
            }
            changed
        };
        if changed {
            reported = position;
            wake();
        }

        // Sleep until there is work again.
        let busy = since.is_some() || owed;
        let room = !finished && pictures.len() < 4 && sounds.len() < 64;
        let wait = if busy && room && !(owed && finished) {
            Duration::ZERO
        } else if since.is_some() {
            Duration::from_millis(5)
        } else {
            Duration::from_secs(3600)
        };
        if owed && finished && pictures.is_empty() {
            owed = false; // sound only: there is no picture to show
        }
        let command = match inbox.recv_timeout(wait) {
            Ok(command) => command,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let now = base + since.map_or(0.0, |at| at.elapsed().as_secs_f64());
        match command {
            Command::Play if since.is_none() => {
                if ended {
                    decoder.seek(0.0);
                    (base, finished) = (0.0, false);
                }
                since = Some(Instant::now());
            }
            Command::Pause if since.is_some() => {
                (base, since) = (now, None);
            }
            Command::Seek(to) => {
                let to = to.clamp(0.0, duration.max(0.0));
                decoder.seek(to);
                pictures.clear();
                sounds.clear();
                generation += 1;
                (base, finished, owed) = (to, false, true);
                since = since.map(|_| Instant::now());
            }
            Command::Muted(value) => muted = value,
            Command::Loop(value) => repeat = value,
            Command::Play | Command::Pause => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIP: &[u8] = include_bytes!("../testdata/clip.mp4");

    fn until(player: &Player, what: impl Fn(Status) -> bool) -> Status {
        let started = Instant::now();
        while !what(player.status()) && started.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(10));
        }
        player.status()
    }

    #[test]
    fn plays_to_the_end_and_seeks() {
        let player = Player::new(CLIP.to_vec(), || {}).expect("playable");
        let status = player.status();
        assert_eq!((status.width, status.height, status.paused), (64, 48, true));
        assert!((status.duration - 1.0).abs() < 0.1, "{}", status.duration);
        let started = Instant::now();
        while player.take_picture().is_none() {
            assert!(started.elapsed() < Duration::from_secs(5), "no first picture");
        }
        player.send(Command::Play);
        assert!(until(&player, |s| s.ended).ended);
        assert!(started.elapsed() >= Duration::from_millis(900), "played too fast");
        player.send(Command::Seek(0.5));
        assert!((until(&player, |s| !s.ended).position - 0.5).abs() < 0.05);
        assert!(Player::new(b"not a film".to_vec(), || {}).is_none());
    }
}
