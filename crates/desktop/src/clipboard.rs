//! Reading the X11 clipboard. winit learns which formats the clipboard holds
//! only when its owner changes, so what was copied before the browser opened
//! could never be pasted. This asks the owner at the moment of pasting.

use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt, CreateWindowAux, EventMask, Property, Window, WindowClass,
};
use x11rb::{CURRENT_TIME, NONE};

/// How long the owner has for each step.
const WAIT: Duration = Duration::from_secs(2);
/// More than anything one would paste into a field.
const LIMIT: usize = 16 * 1024 * 1024;

/// False under Wayland, where winit's own clipboard is the one to use.
pub fn x11() -> bool {
    let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    set("DISPLAY") && !set("WAYLAND_DISPLAY") && !set("WAYLAND_SOCKET")
}

/// The text on the clipboard. Blocks, and the owner may be this very process:
/// never call it on the thread of the event loop.
pub fn read() -> Option<String> {
    let (conn, screen) = x11rb::connect(None).ok()?;
    let window = conn.generate_id().ok()?;
    let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
    let root = conn.setup().roots.get(screen)?.root;
    conn.create_window(0, window, root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &events).ok()?;
    let atom = |name: &str| Some(conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom);
    let (clipboard, utf8, incr, property) =
        (atom("CLIPBOARD")?, atom("UTF8_STRING")?, atom("INCR")?, atom("KYANITE_PASTE")?);
    // Old programs offer only STRING, which is Latin-1.
    for target in [utf8, Atom::from(AtomEnum::STRING)] {
        conn.convert_selection(window, clipboard, target, property, CURRENT_TIME).ok()?;
        conn.flush().ok()?;
        let answer = next(&conn, |event| match event {
            Event::SelectionNotify(e) if e.requestor == window => Some(e.property),
            _ => None,
        })?;
        if answer == NONE {
            continue;
        }
        let (kind, mut data) = take(&conn, window, property)?;
        if kind == incr {
            data = pieces(&conn, window, property)?;
        }
        return Some(if target == utf8 {
            String::from_utf8_lossy(&data).into_owned()
        } else {
            data.into_iter().map(char::from).collect()
        });
    }
    None
}

/// Reads and deletes a property; deleting asks the owner for the next piece.
fn take(conn: &impl Connection, window: Window, property: Atom) -> Option<(Atom, Vec<u8>)> {
    let reply = conn
        .get_property(true, window, property, AtomEnum::ANY, 0, (LIMIT / 4) as u32)
        .ok()?
        .reply()
        .ok()?;
    Some((reply.type_, reply.value))
}

/// Large texts arrive in pieces (INCR), ending with an empty one.
fn pieces(conn: &impl Connection, window: Window, property: Atom) -> Option<Vec<u8>> {
    let mut all = Vec::new();
    loop {
        conn.flush().ok()?;
        next(conn, |event| match event {
            Event::PropertyNotify(e) if e.atom == property && e.state == Property::NEW_VALUE => Some(()),
            _ => None,
        })?;
        let (kind, piece) = take(conn, window, property)?;
        // The notice of the announcement itself, already read and deleted.
        if kind == NONE {
            continue;
        }
        if piece.is_empty() {
            return Some(all);
        }
        if all.len() + piece.len() > LIMIT {
            return None;
        }
        all.extend(piece);
    }
}

fn next<T>(conn: &impl Connection, wanted: impl Fn(Event) -> Option<T>) -> Option<T> {
    let end = Instant::now() + WAIT;
    while Instant::now() < end {
        match conn.poll_for_event().ok()? {
            Some(event) => {
                if let Some(found) = wanted(event) {
                    return Some(found);
                }
            }
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    None
}
