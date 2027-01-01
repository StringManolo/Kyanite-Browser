//! Sound through waveOut, the oldest and most widely present Windows API.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use windows_sys::Win32::Media::Audio::{
    HWAVEOUT, WAVE_FORMAT_PCM, WAVE_MAPPER, WAVEFORMATEX, WAVEHDR, WHDR_DONE, waveOutClose, waveOutOpen,
    waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader, waveOutWrite,
};

/// Bytes queued at most: about a fifth of a second, as with PulseAudio.
const QUEUE: usize = 48000 * 4 / 5;

/// A block the device is playing; both boxes must stay put until it is done.
struct Block {
    header: Box<WAVEHDR>,
    data: Box<[u8]>,
}

/// One playback stream of 48 kHz stereo signed 16-bit sound.
pub struct Output {
    device: HWAVEOUT,
    queued: Mutex<VecDeque<Block>>,
}

impl Output {
    pub fn open() -> Result<Self, String> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: 48000,
            nAvgBytesPerSec: 48000 * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut device: HWAVEOUT = std::ptr::null_mut();
        // SAFETY: `format` is complete and no callback is asked for.
        let error = unsafe { waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, 0) };
        if error != 0 {
            return Err(format!("no sound device (waveOut error {error})"));
        }
        Ok(Self { device, queued: Mutex::new(VecDeque::new()) })
    }

    /// Frees the blocks already played and says how many bytes are left.
    fn collect(&self, queued: &mut VecDeque<Block>) -> usize {
        // SAFETY: the device writes the flag, behind our back (WAVEHDR is packed).
        let done = |b: &Block| unsafe { std::ptr::read_unaligned(std::hint::black_box(&raw const b.header.dwFlags)) } & WHDR_DONE != 0;
        while queued.front().is_some_and(done) {
            if let Some(mut block) = queued.pop_front() {
                // SAFETY: prepared in `write` and finished playing.
                unsafe { waveOutUnprepareHeader(self.device, &mut *block.header, size_of::<WAVEHDR>() as u32) };
            }
        }
        queued.iter().map(|b| b.data.len()).sum()
    }

    /// Waits while the queue is full. False once the device fails.
    pub fn write(&self, samples: &[u8]) -> bool {
        let Ok(mut queued) = self.queued.lock() else { return false };
        while self.collect(&mut queued) >= QUEUE {
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut data: Box<[u8]> = samples.into();
        // SAFETY: an all-zero header is valid.
        let mut header: Box<WAVEHDR> = Box::new(unsafe { std::mem::zeroed() });
        header.lpData = data.as_mut_ptr();
        header.dwBufferLength = data.len() as u32;
        let size = size_of::<WAVEHDR>() as u32;
        // SAFETY: header and data stay alive in `queued` until played or reset.
        let ok = unsafe {
            waveOutPrepareHeader(self.device, &mut *header, size) == 0
                && waveOutWrite(self.device, &mut *header, size) == 0
        };
        if ok {
            queued.push_back(Block { header, data });
        }
        ok
    }

    pub fn flush(&self) {
        // SAFETY: the device is open; a reset marks every block as done.
        unsafe { waveOutReset(self.device) };
        if let Ok(mut queued) = self.queued.lock() {
            self.collect(&mut queued);
        }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.flush();
        // SAFETY: opened in `open` and closed only here.
        unsafe { waveOutClose(self.device) };
    }
}
