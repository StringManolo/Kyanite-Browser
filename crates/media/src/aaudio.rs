//! Sound through AAudio (Android 8 and later).

use std::ffi::c_void;

#[link(name = "aaudio")]
unsafe extern "C" {
    fn AAudio_createStreamBuilder(builder: *mut *mut c_void) -> i32;
    fn AAudioStreamBuilder_setSampleRate(builder: *mut c_void, rate: i32);
    fn AAudioStreamBuilder_setChannelCount(builder: *mut c_void, count: i32);
    fn AAudioStreamBuilder_setFormat(builder: *mut c_void, format: i32);
    fn AAudioStreamBuilder_openStream(builder: *mut c_void, stream: *mut *mut c_void) -> i32;
    fn AAudioStreamBuilder_delete(builder: *mut c_void) -> i32;
    fn AAudioStream_requestStart(stream: *mut c_void) -> i32;
    fn AAudioStream_requestPause(stream: *mut c_void) -> i32;
    fn AAudioStream_requestFlush(stream: *mut c_void) -> i32;
    fn AAudioStream_write(stream: *mut c_void, buffer: *const c_void, frames: i32, timeout: i64) -> i32;
    fn AAudioStream_close(stream: *mut c_void) -> i32;
}

/// One playback stream of 48 kHz stereo signed 16-bit sound.
pub struct Output {
    stream: *mut c_void,
}

impl Output {
    pub fn open() -> Result<Self, String> {
        const I16: i32 = 1;
        // SAFETY: the builder and the stream are checked before use.
        unsafe {
            let mut builder = std::ptr::null_mut();
            if AAudio_createStreamBuilder(&mut builder) != 0 {
                return Err("AAudio is not available".to_owned());
            }
            AAudioStreamBuilder_setSampleRate(builder, 48000);
            AAudioStreamBuilder_setChannelCount(builder, 2);
            AAudioStreamBuilder_setFormat(builder, I16);
            let mut stream = std::ptr::null_mut();
            let error = AAudioStreamBuilder_openStream(builder, &mut stream);
            AAudioStreamBuilder_delete(builder);
            if error != 0 {
                return Err(format!("no sound device (AAudio error {error})"));
            }
            Ok(Self { stream })
        }
    }

    /// Waits while the queue is full. False once the stream is dead.
    pub fn write(&self, samples: &[u8]) -> bool {
        let mut left = samples;
        while left.len() >= 4 {
            // SAFETY: the stream is open; `left` holds that many whole frames.
            let written = unsafe {
                AAudioStream_requestStart(self.stream);
                AAudioStream_write(self.stream, left.as_ptr().cast(), (left.len() / 4) as i32, 1_000_000_000)
            };
            if written <= 0 {
                return false;
            }
            left = &left[written as usize * 4..];
        }
        true
    }

    pub fn flush(&self) {
        // SAFETY: the stream is open. Only a paused stream can be flushed.
        unsafe {
            AAudioStream_requestPause(self.stream);
            AAudioStream_requestFlush(self.stream);
        }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: opened in `open` and closed only here.
        unsafe { AAudioStream_close(self.stream) };
    }
}
