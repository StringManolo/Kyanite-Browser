//! The `<video>` and `<audio>` elements of the open pages and their players.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use blitz_dom::node::{ImageData, RasterImageData, SpecialElementData};
use blitz_dom::{BaseDocument, NodeId};
use kyanite_media::{Command, Player, Source, Status};
use url::Url;

/// A file is held in memory whole; more than this is not loaded.
pub const MOST: usize = 256 * 1024 * 1024;

/// Filled by the loading task: `Some(None)` when there is nothing to play.
pub type Loading = Arc<Mutex<Option<Option<Player>>>>;

struct Element {
    src: Url,
    loading: Loading,
    player: Option<Player>,
    /// Asked for while the file was still on its way.
    waiting: Vec<Command>,
    told: Option<Status>,
    failed: bool,
    /// `loadedmetadata` is out.
    announced: bool,
}

/// What the scripts and the screen have to hear about.
#[derive(Default)]
pub struct News {
    pub events: Vec<(NodeId, &'static str, Status)>,
    pub redraw: bool,
}

/// By page load and element.
#[derive(Default)]
pub struct Players(HashMap<(u64, NodeId), Element>, HashMap<(u64, u32), Source>);

/// The address a media element asks for: `src`, or the first MP4 `<source>`.
pub fn source(doc: &BaseDocument, id: NodeId, base: &Url) -> Option<Url> {
    let attr = |id: NodeId, name: &str| {
        let element = doc.get_node(id)?.element_data()?;
        element.attrs().iter().find(|a| &*a.name.local == name).map(|a| a.value.to_string())
    };
    let written = attr(id, "src").or_else(|| {
        doc.get_node(id)?.children.iter().find_map(|&child| {
            let playable = attr(child, "type").is_none_or(|t| t.starts_with("video/mp4") || t.starts_with("audio/mp4"));
            attr(child, "src").filter(|_| playable)
        })
    })?;
    // The only `blob:` addresses played are those of a `MediaSource`.
    base.join(&written).ok().filter(|url| matches!(url.scheme(), "http" | "https" | "data") || stream(url).is_some())
}

/// The `MediaSource` an address stands for.
pub fn stream(url: &Url) -> Option<u32> {
    url.as_str().strip_prefix("blob:kyanite-mse/")?.parse().ok()
}

impl Players {
    /// The buffers of one `MediaSource` of a page.
    pub fn source(&mut self, seq: u64, id: u32) -> Source {
        self.1.entry((seq, id)).or_default().clone()
    }

    pub fn forget(&mut self, keep: impl Fn(u64) -> bool) {
        self.1.retain(|&(seq, _), _| keep(seq));
    }

    /// Forgets, and so silences, the elements `keep` rejects.
    pub fn retain(&mut self, keep: impl Fn(u64, NodeId) -> bool) {
        self.0.retain(|&(seq, id), _| keep(seq, id));
    }

    /// Notes that the element wants `src`. True when a load has to start.
    pub fn want(&mut self, seq: u64, id: NodeId, src: Url) -> Option<Loading> {
        if self.0.get(&(seq, id)).is_some_and(|e| e.src == src) {
            return None;
        }
        let loading = Loading::default();
        let waiting = self.0.remove(&(seq, id)).map(|e| e.waiting).unwrap_or_default();
        self.0.insert(
            (seq, id),
            Element { src, loading: loading.clone(), player: None, waiting, told: None, failed: false, announced: false },
        );
        Some(loading)
    }

    pub fn command(&mut self, seq: u64, id: NodeId, command: Command) {
        let Some(element) = self.0.get_mut(&(seq, id)) else { return };
        match &element.player {
            Some(player) => player.send(command),
            None => element.waiting.push(command),
        }
    }

    pub fn toggle(&mut self, seq: u64, id: NodeId) {
        let paused = self.0.get(&(seq, id)).and_then(|e| e.player.as_ref()).is_none_or(|p| p.status().paused);
        self.command(seq, id, if paused { Command::Play } else { Command::Pause });
    }

    /// Takes what the players of one page have done since the last call.
    pub fn update(&mut self, seq: u64, doc: &mut BaseDocument) -> News {
        let mut news = News::default();
        for (&(_, id), element) in self.0.iter_mut().filter(|((page, _), _)| *page == seq) {
            if element.player.is_none() && !element.failed {
                let arrived = element.loading.lock().unwrap_or_else(PoisonError::into_inner).take();
                match arrived {
                    Some(Some(player)) => {
                        let has = |name: &str| {
                            doc.get_node(id)
                                .and_then(|n| n.element_data())
                                .is_some_and(|e| e.attrs().iter().any(|a| &*a.name.local == name))
                        };
                        player.send(Command::Muted(has("muted")));
                        player.send(Command::Loop(has("loop")));
                        if has("autoplay") {
                            player.send(Command::Play);
                        }
                        for command in element.waiting.drain(..) {
                            player.send(command);
                        }
                        element.player = Some(player);
                    }
                    Some(None) => {
                        element.failed = true;
                        news.events.push((id, "error", Status { paused: true, ..Status::default() }));
                    }
                    None => {}
                }
            }
            let Some(player) = &element.player else { continue };
            if let Some(picture) = player.take_picture()
                .inspect(|_| kyanite_perf::event("media.frame", "", ""))
                && let Some(data) = doc.get_node_mut(id).and_then(|n| n.element_data_mut())
            {
                let image = RasterImageData::new(picture.width, picture.height, Arc::new(picture.rgba));
                data.special_data = SpecialElementData::Image(Box::new(ImageData::Raster(image)));
                news.redraw = true;
            }
            let now = player.status();
            // A stream knows its size once its first picture is out.
            if !element.announced && (now.width > 0 || (stream(&element.src).is_none() || now.position > 0.0)) {
                element.announced = true;
                news.events.push((id, "loadedmetadata", now));
            }
            let before = element.told.replace(now);
            let was_paused = before.is_none_or(|s| s.paused);
            if was_paused && !now.paused {
                news.events.push((id, "play", now));
                news.events.push((id, "playing", now));
            }
            if before.is_some_and(|s| s.position != now.position) {
                news.events.push((id, "timeupdate", now));
            }
            if !was_paused && now.paused {
                news.events.push((id, "pause", now));
            }
            if now.ended && !before.is_some_and(|s| s.ended) {
                news.events.push((id, "ended", now));
            }
        }
        news
    }
}
