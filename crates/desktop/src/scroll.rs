//! Scrollbars drawn in the toolbar document, next to the page.

use std::cell::RefCell;

use blitz_dom::{BaseDocument, NodeId};
use winit_core::event::{ElementState, WindowEvent};

const MIN_THUMB: f64 = 24.0;

/// One direction: how far the page is, how much is seen, how much there is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Axis {
    offset: f64,
    seen: f64,
    total: f64,
}

impl Axis {
    fn needed(&self) -> bool {
        self.total > self.seen + 1.0
    }

    /// Position and length of the thumb on a track of length `track`.
    fn thumb(&self, track: f64) -> (f64, f64) {
        let length = (track * self.seen / self.total).clamp(MIN_THUMB.min(track), track);
        let free = self.total - self.seen;
        let start = (track - length) * (self.offset / free).clamp(0.0, 1.0);
        (start, length)
    }

    /// The offset that puts the start of the thumb at `start`.
    fn offset_at(&self, start: f64, track: f64) -> f64 {
        let (_, length) = self.thumb(track);
        let room = (track - length).max(1.0);
        (start / room).clamp(0.0, 1.0) * (self.total - self.seen)
    }
}

#[derive(Default)]
pub struct Scrollbars {
    shown: [Axis; 2],
    pointer: (f64, f64),
    /// Axis being dragged and where the thumb was grabbed.
    drag: Option<(usize, f64)>,
}

fn find(doc: &BaseDocument, selector: &str) -> Option<NodeId> {
    doc.query_selector(selector).ok().flatten()
}

/// Left, top, width and height of an element, in CSS pixels.
fn rect(doc: &BaseDocument, selector: &str) -> Option<[f64; 4]> {
    let node = doc.get_node(find(doc, selector)?)?;
    let at = node.absolute_position(0.0, 0.0);
    let size = node.final_layout().size;
    Some([at.x as f64, at.y as f64, size.width as f64, size.height as f64])
}

fn measure(page: &BaseDocument) -> [Axis; 2] {
    let viewport = page.viewport();
    let scale = viewport.scale_f64();
    let scroll = page.viewport_scroll();
    // The same extent Blitz uses to limit the scroll of the viewport.
    let root = page.root_element();
    let layout = root.final_layout();
    let width = layout.size.width.max(root.scroll_width()) as f64;
    let height = layout.size.height.max(root.scroll_height()) as f64;
    [
        Axis { offset: scroll.x, seen: viewport.window_size.0 as f64 / scale, total: width },
        Axis { offset: scroll.y, seen: viewport.window_size.1 as f64 / scale, total: height },
    ]
}

impl Scrollbars {
    /// Moves the thumbs to match the page. True if something changed.
    pub fn update(&mut self, chrome: &mut BaseDocument, page: Option<&RefCell<BaseDocument>>) -> bool {
        let axes = match page.map(RefCell::try_borrow) {
            Some(Ok(page)) => measure(&page),
            Some(Err(_)) => return false,
            None => Default::default(),
        };
        let mut changed = false;
        // Index 0 is horizontal, 1 vertical.
        for (i, (bar, thumb, start, length)) in
            [("#hbar", "#hthumb", "left", "width"), ("#vbar", "#vthumb", "top", "height")]
                .into_iter()
                .enumerate()
        {
            let track = rect(chrome, bar).map_or(0.0, |r| r[2 + i]);
            let axis = axes[i];
            let (Some(bar), Some(thumb)) = (find(chrome, bar), find(chrome, thumb)) else { continue };
            // A bar that has just appeared has no size until the next layout.
            if axis == self.shown[i] && (track > 0.0 || !axis.needed()) {
                continue;
            }
            chrome.set_style_property(bar, "display", if axis.needed() { "block" } else { "none" });
            if axis.needed() && track > 0.0 {
                let (at, size) = axis.thumb(track);
                chrome.set_style_property(thumb, start, &format!("{at:.1}px"));
                chrome.set_style_property(thumb, length, &format!("{size:.1}px"));
                self.shown[i] = axis;
            } else if !axis.needed() {
                self.shown[i] = axis;
            }
            changed = true;
        }
        changed
    }

    pub fn handle(&mut self, event: &WindowEvent, chrome: &BaseDocument, page: &RefCell<BaseDocument>) -> bool {
        let scale = chrome.viewport().scale_f64();
        match event {
            WindowEvent::PointerMoved { position, .. } => {
                self.pointer = (position.x / scale, position.y / scale);
                let Some((axis, grab)) = self.drag else { return false };
                self.scroll_to(axis, grab, chrome, page);
                true
            }
            WindowEvent::PointerButton { state: ElementState::Released, .. } => self.drag.take().is_some(),
            WindowEvent::PointerButton { state: ElementState::Pressed, position, .. } => {
                self.pointer = (position.x / scale, position.y / scale);
                let (x, y) = self.pointer;
                for (i, bar) in [(0, "#hbar"), (1, "#vbar")] {
                    let Some([left, top, width, height]) = rect(chrome, bar) else { continue };
                    if !self.shown[i].needed() || x < left || y < top || x >= left + width || y >= top + height {
                        continue;
                    }
                    let (along, track) = if i == 0 { (x - left, width) } else { (y - top, height) };
                    let (start, length) = self.shown[i].thumb(track);
                    // Grab the thumb where it was clicked, or centre it there.
                    let grab = if (start..start + length).contains(&along) { along - start } else { length / 2.0 };
                    self.drag = Some((i, grab));
                    self.scroll_to(i, grab, chrome, page);
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    fn scroll_to(&self, axis: usize, grab: f64, chrome: &BaseDocument, page: &RefCell<BaseDocument>) {
        let Some(bar) = rect(chrome, if axis == 0 { "#hbar" } else { "#vbar" }) else { return };
        let along = if axis == 0 { self.pointer.0 } else { self.pointer.1 } - bar[axis];
        let Ok(mut page) = page.try_borrow_mut() else { return };
        let offset = measure(&page)[axis].offset_at(along - grab, bar[2 + axis]);
        let mut scroll = page.viewport_scroll();
        if axis == 0 {
            scroll.x = offset;
        } else {
            scroll.y = offset;
        }
        page.set_viewport_scroll(scroll);
    }
}
