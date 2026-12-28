//! What a page streams through Media Source: fragmented MP4 appended piece by
//! piece to one buffer per track. The boxes are read here only far enough to
//! know when each fragment plays.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Bytes one track may hold.
const MOST: usize = 160 * 1024 * 1024;

fn number(b: &[u8]) -> u64 {
    b.iter().fold(0, |n, &x| n << 8 | u64::from(x))
}

/// The boxes directly inside `data`, as type and body.
fn boxes(mut data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let (size, header) = head(data)?;
        let found = (&data[4..8], data.get(header..size)?);
        data = &data[size..];
        Some(found)
    })
}

/// Size and header length of the box that starts `data`.
fn head(data: &[u8]) -> Option<(usize, usize)> {
    let short = number(data.get(..4)?) as usize;
    data.get(4..8)?;
    let (size, header) = match short {
        1 => (usize::try_from(number(data.get(8..16)?)).ok()?, 16),
        _ => (short, 8),
    };
    (size >= header).then_some((size, header))
}

fn inside<'a>(data: &'a [u8], path: &[&[u8; 4]]) -> Option<&'a [u8]> {
    path.iter().try_fold(data, |data, name| boxes(data).find(|(n, _)| n == name).map(|(_, body)| body))
}

#[derive(Default)]
struct Track {
    /// `ftyp` and `moov`.
    init: Arc<Vec<u8>>,
    /// Counts the `init` segments, so a decoder knows to start over.
    version: u32,
    timescale: u64,
    default_duration: u64,
    /// Appended and not yet a whole box.
    partial: Vec<u8>,
    /// Boxes waiting for their `mdat`.
    head: Vec<u8>,
    times: Option<(f64, f64)>,
    /// By start time in microseconds: end time and bytes.
    fragments: BTreeMap<i64, (f64, Arc<Vec<u8>>)>,
    offset: f64,
}

fn micros(t: f64) -> i64 {
    (t * 1e6) as i64
}

/// Fragments this close count as touching.
const GAP: f64 = 0.25;

impl Track {
    fn append(&mut self, data: &[u8]) -> bool {
        self.partial.extend_from_slice(data);
        let mut used = 0;
        while let Some((size, header)) = head(&self.partial[used..]) {
            let Some(whole) = self.partial.get(used..used + size) else { break };
            let (name, body) = (&whole[4..8], &whole[header..]);
            match name {
                b"ftyp" => self.head = whole.to_vec(),
                b"moov" => {
                    let trak = inside(body, &[b"trak", b"mdia", b"mdhd"]);
                    self.timescale = trak.map_or(0, |m| {
                        let at = if m.first() == Some(&1) { 20 } else { 12 };
                        m.get(at..at + 4).map_or(0, number)
                    });
                    self.default_duration =
                        inside(body, &[b"mvex", b"trex"]).and_then(|t| t.get(12..16)).map_or(0, number);
                    let mut init = std::mem::take(&mut self.head);
                    init.extend_from_slice(whole);
                    self.init = Arc::new(init);
                    self.version += 1;
                }
                b"moof" => {
                    self.times = self.span(body);
                    self.head.clear();
                    self.head.extend_from_slice(whole);
                }
                b"mdat" => {
                    if let Some((start, end)) = self.times.take() {
                        let mut bytes = std::mem::take(&mut self.head);
                        bytes.extend_from_slice(whole);
                        self.remove(start + 0.01, end - 0.01);
                        self.fragments.insert(micros(start), (end, Arc::new(bytes)));
                    }
                }
                // `sidx`, `styp`, `emsg`: not needed to decode.
                _ => {}
            }
            used += size;
        }
        self.partial.drain(..used);
        let held: usize = self.fragments.values().map(|(_, b)| b.len()).sum();
        held + self.partial.len() <= MOST
    }

    /// Start and end of a movie fragment, in seconds.
    fn span(&self, moof: &[u8]) -> Option<(f64, f64)> {
        if self.timescale == 0 {
            return None;
        }
        let traf = inside(moof, &[b"traf"])?;
        let tfdt = inside(traf, &[b"tfdt"])?;
        let base = number(tfdt.get(4..if tfdt.first() == Some(&1) { 12 } else { 8 })?);
        let tfhd = inside(traf, &[b"tfhd"])?;
        let flags = number(tfhd.get(1..4)?);
        let mut usual = self.default_duration;
        if flags & 0x08 != 0 {
            let at = 8 + if flags & 0x01 != 0 { 8 } else { 0 } + if flags & 0x02 != 0 { 4 } else { 0 };
            usual = number(tfhd.get(at..at + 4)?);
        }
        let mut total = 0;
        for (_, run) in boxes(traf).filter(|(name, _)| name == b"trun") {
            let flags = number(run.get(1..4)?);
            let count = number(run.get(4..8)?) as usize;
            if flags & 0x100 == 0 {
                total += usual * count as u64;
                continue;
            }
            let mut at = 8 + if flags & 0x01 != 0 { 4 } else { 0 } + if flags & 0x04 != 0 { 4 } else { 0 };
            let each = [0x100, 0x200, 0x400, 0x800].iter().filter(|&&f| flags & f != 0).count() * 4;
            for _ in 0..count {
                total += number(run.get(at..at + 4)?);
                at += each;
            }
        }
        let start = base as f64 / self.timescale as f64 + self.offset;
        Some((start, start + total as f64 / self.timescale as f64))
    }

    fn remove(&mut self, from: f64, to: f64) {
        self.fragments.retain(|&start, (end, _)| *end <= from || start as f64 / 1e6 >= to);
    }

    fn ranges(&self) -> Vec<(f64, f64)> {
        let mut ranges: Vec<(f64, f64)> = Vec::new();
        for (&start, &(end, _)) in &self.fragments {
            let start = start as f64 / 1e6;
            match ranges.last_mut() {
                Some(last) if start <= last.1 + GAP => last.1 = last.1.max(end),
                _ => ranges.push((start, end)),
            }
        }
        ranges
    }
}

/// A fragment with what is needed to decode it.
pub(crate) struct Segment {
    pub init: Arc<Vec<u8>>,
    pub version: u32,
    pub bytes: Arc<Vec<u8>>,
    pub end: f64,
}

#[derive(Default)]
struct Buffers {
    tracks: BTreeMap<u32, Track>,
    duration: f64,
    ended: bool,
}

/// The buffers of one `MediaSource`, shared between the page and its player.
#[derive(Clone, Default)]
pub struct Source(Arc<Mutex<Buffers>>);

impl Source {
    fn lock(&self) -> MutexGuard<'_, Buffers> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// False when the track holds too much.
    pub fn append(&self, track: u32, data: &[u8]) -> bool {
        let mut buffers = self.lock();
        buffers.ended = false;
        buffers.tracks.entry(track).or_default().append(data)
    }

    pub fn remove(&self, track: u32, from: f64, to: f64) {
        if let Some(track) = self.lock().tracks.get_mut(&track) {
            track.remove(from, to);
        }
    }

    /// Drops a half appended box.
    pub fn abort(&self, track: u32) {
        if let Some(track) = self.lock().tracks.get_mut(&track) {
            track.partial.clear();
            track.times = None;
        }
    }

    pub fn set_offset(&self, track: u32, offset: f64) {
        self.lock().tracks.entry(track).or_default().offset = offset;
    }

    pub fn set_duration(&self, duration: f64) {
        self.lock().duration = duration;
    }

    pub fn end(&self) {
        self.lock().ended = true;
    }

    pub fn ranges(&self, track: u32) -> Vec<(f64, f64)> {
        self.lock().tracks.get(&track).map(Track::ranges).unwrap_or_default()
    }

    pub(crate) fn tracks(&self) -> Vec<u32> {
        self.lock().tracks.keys().copied().collect()
    }

    pub(crate) fn ended(&self) -> bool {
        self.lock().ended
    }

    /// As set by the page, or what has arrived.
    pub fn duration(&self) -> f64 {
        let buffers = self.lock();
        let last = buffers.tracks.values().flat_map(|t| t.fragments.values()).map(|f| f.0).fold(0.0, f64::max);
        if buffers.duration.is_finite() && buffers.duration > 0.0 { buffers.duration } else { last }
    }

    /// How far every track reaches without a hole from `time` on. A buffer
    /// that begins just after `time` counts.
    pub(crate) fn ready_until(&self, time: f64) -> Option<f64> {
        let buffers = self.lock();
        let mut all = buffers.tracks.values().filter(|t| t.version > 0).peekable();
        all.peek()?;
        all.try_fold(f64::INFINITY, |least, track| {
            let range = track.ranges().into_iter().find(|&(start, end)| start <= time + 1.0 && end > time + 0.01)?;
            Some(least.min(range.1))
        })
    }

    /// The first fragment of `track` that ends after `time`, if it is close.
    pub(crate) fn segment(&self, track: u32, time: f64) -> Option<Segment> {
        let buffers = self.lock();
        let track = buffers.tracks.get(&track)?;
        let (&start, (end, bytes)) = track.fragments.iter().find(|(_, (end, _))| *end > time + 0.01)?;
        let start = start as f64 / 1e6;
        (start <= time + 1.0).then(|| Segment {
            init: track.init.clone(),
            version: track.version,
            bytes: bytes.clone(),
            end: *end,
        })
    }
}
