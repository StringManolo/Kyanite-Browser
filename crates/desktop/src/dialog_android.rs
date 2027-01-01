//! The same dialog as on the desktop, drawn by Blitz and shown by `MainActivity`.

use jni::objects::{JIntArray, JValue};
use kyanite_js::DialogKind;

use super::{HEIGHT, WIDTH, document, inside, pixels};
use crate::android::java;
use crate::i18n::Lang;

pub(super) fn run(
    kind: DialogKind,
    site: &str,
    message: &str,
    mut value: String,
    lang: Lang,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let show = |image: &[u8]| {
        // BGRA bytes are ARGB integers to Java.
        let argb: Vec<i32> = image.chunks_exact(4).map(|p| i32::from_le_bytes([p[0], p[1], p[2], 255])).collect();
        java(|env, activity| {
            let array = env.new_int_array(argb.len() as i32)?;
            env.set_int_array_region(&array, 0, &argb)?;
            let typing = kind == DialogKind::Prompt;
            env.call_method(activity, "dialog", "([IIIZ)V", &[
                JValue::Object(&array), i32::from(WIDTH).into(), i32::from(HEIGHT).into(), u8::from(typing).into(),
            ])?
            .v()
        })
        .ok_or("cannot show the dialog")
    };
    let mut document_now = document(kind, site, message, &value, lang);
    show(&pixels(&mut document_now))?;
    let answer = loop {
        let event = java(|env, activity| {
            let array = JIntArray::from(env.call_method(activity, "dialogEvent", "()[I", &[])?.l()?);
            let mut event = [0; 3];
            env.get_int_array_region(&array, 0, &mut event)?;
            Ok(event)
        });
        let changed = match event {
            None | Some([0, ..]) => break None,
            Some([1, x, y]) => {
                if inside(&document_now, "#ok", x.into(), y.into()) {
                    break Some(value);
                }
                if inside(&document_now, "#cancel", x.into(), y.into()) {
                    break None;
                }
                false
            }
            Some([_, 13, _]) => break Some(value),
            Some([_, 8, _]) => value.pop().is_some(),
            Some([_, code, _]) => char::from_u32(code as u32)
                .filter(|_| kind == DialogKind::Prompt)
                .map(|c| value.push(c))
                .is_some(),
        };
        if changed {
            document_now = document(kind, site, message, &value, lang);
            show(&pixels(&mut document_now))?;
        }
    };
    java(|env, activity| env.call_method(activity, "closeDialog", "()V", &[])?.v());
    Ok(answer)
}
