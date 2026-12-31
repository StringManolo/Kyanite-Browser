//! Sound through PulseAudio (or PipeWire's stand-in for it). The library is
//! loaded when first needed, so the browser still starts, silently, without it.

use std::ffi::{c_char, c_int, c_void, CStr};

#[repr(C)]
struct Spec {
    format: c_int,
    rate: u32,
    channels: u8,
}

/// Sizes in bytes; `u32::MAX` leaves one to the server.
#[repr(C)]
struct Buffering {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type New = unsafe extern "C" fn(
    *const c_char, *const c_char, c_int, *const c_char, *const c_char,
    *const Spec, *const c_void, *const Buffering, *mut c_int,
) -> *mut c_void;
type Write = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
type Plain = unsafe extern "C" fn(*mut c_void);
type Flush = unsafe extern "C" fn(*mut c_void, *mut c_int) -> c_int;

unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// One playback stream of 48 kHz stereo signed 16-bit sound.
pub struct Output {
    stream: *mut c_void,
    write: Write,
    flush: Flush,
    free: Plain,
}

impl Output {
    /// The error says what was missing, for the log.
    pub fn open() -> Result<Self, String> {
        const NOW: c_int = 2;
        const PLAYBACK: c_int = 1;
        const S16LE: c_int = 3;
        // SAFETY: the names and signatures are those of libpulse-simple.
        unsafe {
            let library = dlopen(c"libpulse-simple.so.0".as_ptr(), NOW);
            if library.is_null() {
                return Err("libpulse-simple.so.0 is not installed".to_owned());
            }
            let symbol = |name: &CStr| {
                let found = dlsym(library, name.as_ptr());
                (!found.is_null()).then_some(found).ok_or_else(|| format!("libpulse-simple lacks {name:?}"))
            };
            let new: New = std::mem::transmute::<*mut c_void, New>(symbol(c"pa_simple_new")?);
            let write = std::mem::transmute::<*mut c_void, Write>(symbol(c"pa_simple_write")?);
            let flush = std::mem::transmute::<*mut c_void, Flush>(symbol(c"pa_simple_flush")?);
            let free = std::mem::transmute::<*mut c_void, Plain>(symbol(c"pa_simple_free")?);
            let spec = Spec { format: S16LE, rate: 48000, channels: 2 };
            // About a fifth of a second queued at the server.
            let buffering = Buffering {
                maxlength: u32::MAX,
                tlength: 48000 * 4 / 5,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: u32::MAX,
            };
            let mut error = 0;
            let stream = new(
                std::ptr::null(), c"Kyanite".as_ptr(), PLAYBACK, std::ptr::null(), c"media".as_ptr(),
                &spec, std::ptr::null(), &buffering, &mut error,
            );
            if stream.is_null() {
                let server = std::env::var("PULSE_SERVER").unwrap_or_else(|_| "not set".to_owned());
                return Err(format!("no PulseAudio server (error {error}, PULSE_SERVER {server})"));
            }
            Ok(Self { stream, write, flush, free })
        }
    }

    /// Waits while the server's queue is full. False once the stream is dead.
    pub fn write(&self, samples: &[u8]) -> bool {
        let mut error = 0;
        // SAFETY: the stream is open and the slice is readable.
        unsafe { (self.write)(self.stream, samples.as_ptr().cast(), samples.len(), &mut error) == 0 }
    }

    pub fn flush(&self) {
        let mut error = 0;
        // SAFETY: the stream is open.
        unsafe { (self.flush)(self.stream, &mut error) };
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: opened in `open` and freed only here.
        unsafe { (self.free)(self.stream) };
    }
}
