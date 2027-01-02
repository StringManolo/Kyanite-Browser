//! Calls into `MainActivity`, and the keys it sends back.

use std::sync::OnceLock;

use blitz_shell::{BlitzShellEvent, BlitzShellProxy, current_android_app};
use jni::objects::{JClass, JObject, JValueOwned};
use jni::{JNIEnv, JavaVM};

/// A character typed on the on-screen keyboard.
pub struct Typed(pub u32);

pub static PROXY: OnceLock<BlitzShellProxy> = OnceLock::new();

#[unsafe(no_mangle)]
extern "system" fn Java_dev_kyanite_browser_MainActivity_key(_: JNIEnv, _: JClass, code: i32) {
    if let Some(proxy) = PROXY.get() {
        proxy.send_event(BlitzShellEvent::Embedder(std::sync::Arc::new(Typed(code as u32))));
    }
}

/// Runs `call` with the activity, and logs what Java refuses.
pub fn java<T>(call: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let app = current_android_app();
    let result = (|| {
        // SAFETY: both pointers come from the running activity.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let mut env = vm.attach_current_thread_permanently()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        env.with_local_frame(16, |env| call(env, &activity))
    })();
    result.map_err(|e: jni::errors::Error| kyanite_core::log::line(&format!("java: {e}"))).ok()
}

/// The surface reaches under the status bar, and winit reports no safe area.
pub fn top_inset() -> i32 {
    java(|env, activity| env.call_method(activity, "topInset", "()I", &[])?.i()).unwrap_or(24)
}

pub fn clipboard() -> Option<String> {
    java(|env, activity| {
        let text = env.call_method(activity, "clipboard", "()Ljava/lang/String;", &[])?.l()?;
        if text.is_null() {
            return Ok(None);
        }
        Ok(Some(env.get_string(&text.into())?.into()))
    })
    .flatten()
}

pub fn set_clipboard(text: &str) {
    java(|env, activity| {
        let text = env.new_string(text)?;
        env.call_method(activity, "setClipboard", "(Ljava/lang/String;)V", &[(&text).into()])?.v()
    });
}

pub fn keyboard(show: bool) {
    java(|env, activity| {
        env.call_method(activity, "keyboard", "(Z)V", &[u8::from(show).into()]).map(JValueOwned::v)?
    });
}
