//! `alert`, `confirm` and `prompt`. A script waits for the answer, so this is
//! a window of its own with its own X connection, drawn by Blitz.

use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{BaseDocument, DocumentConfig};
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};
use kyanite_core::escape;
use kyanite_js::DialogKind;
#[cfg(all(unix, not(target_os = "android")))]
use x11rb::connection::Connection;
#[cfg(all(unix, not(target_os = "android")))]
use x11rb::protocol::Event;
#[cfg(all(unix, not(target_os = "android")))]
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask, ImageFormat, InputFocus, PropMode,
    WindowClass,
};
#[cfg(all(unix, not(target_os = "android")))]
use x11rb::wrapper::ConnectionExt as _;

use crate::i18n::Lang;

const WIDTH: u16 = 420;
const HEIGHT: u16 = 210;

fn document(kind: DialogKind, site: &str, message: &str, value: &str, lang: Lang) -> BaseDocument {
    let spanish = lang.tag().starts_with("es");
    let (ok, cancel) = if spanish { ("Aceptar", "Cancelar") } else { ("OK", "Cancel") };
    let message: String = message.chars().take(600).collect();
    let field =
        if kind == DialogKind::Prompt { format!("<div id=field>{}|</div>", escape(value)) } else { String::new() };
    let cancel = if kind == DialogKind::Alert { String::new() } else { format!("<span id=cancel>{cancel}</span>") };
    let html = format!(
        "<style>html,body{{margin:0;background:#f4f5f7;color:#16181d;font:14px sans-serif}}\
         #text{{position:absolute;left:18px;top:12px;width:384px;height:96px;overflow:hidden;white-space:pre-wrap}}\
         small{{color:#687080}}\
         #field{{position:absolute;left:18px;top:112px;width:370px;height:20px;padding:6px;overflow:hidden;\
         white-space:nowrap;background:#fff;border:1px solid #9aa3b2;border-radius:6px}}\
         #buttons{{position:absolute;right:18px;top:158px;display:flex;gap:10px}}\
         span{{padding:8px 22px;border-radius:8px;background:#dfe3ea}}#ok{{background:#1457c9;color:#fff}}</style>\
         <div id=text><small>{}</small><br>{}</div>{field}<div id=buttons>{cancel}<span id=ok>{ok}</span></div>",
        escape(site),
        escape(&message),
    );
    let viewport = Viewport::new(u32::from(WIDTH), u32::from(HEIGHT), 1.0, ColorScheme::Light);
    let mut document =
        HtmlDocument::from_markup(&html, DocumentConfig { viewport: Some(viewport), ..Default::default() })
            .into_inner();
    document.resolve_at_time_origin();
    document
}

fn pixels(document: &mut BaseDocument) -> Vec<u8> {
    let (width, height) = (u32::from(WIDTH), u32::from(HEIGHT));
    let mut buffer = anyrender::render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| blitz_paint::paint_scene(scene, document, 1.0, width, height, 0, 0),
        width,
        height,
    );
    // RGBA to the BGRX of X.
    for pixel in buffer.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    buffer
}

fn inside(document: &BaseDocument, selector: &str, x: f64, y: f64) -> bool {
    let Ok(Some(node)) = document.query_selector(selector) else {
        return false;
    };
    document
        .get_client_bounding_rect(node)
        .is_some_and(|r| x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height)
}

/// Shows the dialog and waits. `None` is "cancel".
pub fn ask(kind: DialogKind, site: &str, message: &str, value: &str, lang: Lang) -> Option<String> {
    match run(kind, site, message, value.to_owned(), lang) {
        Ok(answer) => answer,
        Err(error) => {
            kyanite_core::log::line(&format!("could not show a dialog: {error}"));
            None
        }
    }
}

#[cfg(all(unix, not(target_os = "android")))]
fn run(
    kind: DialogKind,
    site: &str,
    message: &str,
    mut value: String,
    lang: Lang,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let (connection, number) = x11rb::connect(None)?;
    let setup = connection.setup();
    let screen = &setup.roots[number];
    let window = connection.generate_id()?;
    let x = (screen.width_in_pixels.saturating_sub(WIDTH) / 2) as i16;
    let y = (screen.height_in_pixels.saturating_sub(HEIGHT) / 2) as i16;
    let events = EventMask::EXPOSURE | EventMask::BUTTON_PRESS | EventMask::KEY_PRESS;
    connection.create_window(
        screen.root_depth,
        window,
        screen.root,
        x,
        y,
        WIDTH,
        HEIGHT,
        1,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new().event_mask(events).background_pixel(screen.white_pixel),
    )?;
    connection.change_property8(PropMode::REPLACE, window, AtomEnum::WM_NAME, AtomEnum::STRING, b"Kyanite")?;
    let protocols = connection.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
    let close = connection.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
    connection.change_property32(PropMode::REPLACE, window, protocols, AtomEnum::ATOM, &[close])?;
    let gc = connection.generate_id()?;
    connection.create_gc(gc, window, &CreateGCAux::new())?;
    connection.map_window(window)?;

    let (first, last) = (setup.min_keycode, setup.max_keycode);
    let keys = connection.get_keyboard_mapping(first, last - first + 1)?.reply()?;
    let per = usize::from(keys.keysyms_per_keycode);

    let mut document_now = document(kind, site, message, &value, lang);
    let mut image = pixels(&mut document_now);
    let depth = screen.root_depth;
    let draw =
        |image: &[u8]| connection.put_image(ImageFormat::Z_PIXMAP, window, gc, WIDTH, HEIGHT, 0, 0, 0, depth, image);
    connection.flush()?;
    let answer = loop {
        let mut changed = false;
        match connection.wait_for_event()? {
            Event::Expose(_) => {
                draw(&image)?;
                // Now that it is visible the keys can go to it.
                connection.set_input_focus(InputFocus::POINTER_ROOT, window, x11rb::CURRENT_TIME)?;
                connection.flush()?;
            }
            Event::ClientMessage(e) if e.data.as_data32()[0] == close => break None,
            Event::ButtonPress(e) => {
                let (x, y) = (f64::from(e.event_x), f64::from(e.event_y));
                if inside(&document_now, "#ok", x, y) {
                    break Some(value);
                }
                if inside(&document_now, "#cancel", x, y) {
                    break None;
                }
            }
            Event::KeyPress(e) => {
                let row = usize::from(e.detail - first) * per;
                let state = u16::from(e.state);
                // AltGr is the fifth modifier; Shift picks the second symbol.
                let level = usize::from(state & 1 != 0) + if state & 0x80 != 0 { 4 } else { 0 };
                let at = |i: usize| keys.keysyms.get(row + i).copied().filter(|&k| i < per && k != 0);
                let symbol = at(level).or_else(|| at(0)).unwrap_or(0);
                match symbol {
                    0xff0d | 0xff8d => break Some(value),
                    0xff1b => break None,
                    0xff08 if kind == DialogKind::Prompt => changed = value.pop().is_some(),
                    0x20..=0x7e | 0xa0..=0xff | 0x0100_0000.. if kind == DialogKind::Prompt => {
                        if let Some(c) = char::from_u32(symbol & 0x00ff_ffff) {
                            value.push(c);
                            changed = true;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if changed {
            document_now = document(kind, site, message, &value, lang);
            image = pixels(&mut document_now);
            draw(&image)?;
            connection.flush()?;
        }
    };
    connection.destroy_window(window)?;
    connection.flush()?;
    Ok(answer)
}

#[cfg(windows)]
#[path = "dialog_windows.rs"]
mod windows;
#[cfg(windows)]
use windows::run;
#[cfg(target_os = "android")]
#[path = "dialog_android.rs"]
mod android;
#[cfg(target_os = "android")]
use android::run;
