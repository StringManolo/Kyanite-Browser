//! Tabs and per-tab history. No UI here.

use url::Url;

/// What a load does to the history once it succeeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visit {
    New,
    /// Back, forward and reload: move to this history entry.
    At(usize),
}

/// One step of the history of a tab.
#[derive(Debug)]
struct Entry {
    url: Url,
    /// The load whose document this entry shows: entries that share it are
    /// changed between without loading anything.
    doc: u64,
    /// What the page calls the entry.
    key: u32,
}

/// Where back or forward lead.
#[derive(Debug, PartialEq)]
pub struct Step {
    pub url: Url,
    pub index: usize,
    /// Set if the page that is showing made the entry.
    pub same_document: Option<u32>,
}

#[derive(Debug)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub loading: bool,
    /// Nothing about this tab is remembered.
    pub private: bool,
    history: Vec<Entry>,
    pos: usize,
    /// Number of the latest load; older replies are ignored.
    seq: u64,
}

impl Tab {
    pub fn url(&self) -> Option<&Url> {
        self.history.get(self.pos).map(|e| &e.url)
    }

    /// `n` entries forward, or back if negative.
    pub fn step(&self, n: i32) -> Option<Step> {
        let index = self.pos.checked_add_signed(n as isize).filter(|_| n != 0)?;
        let entry = self.history.get(index)?;
        let same = self.history.get(self.pos).is_some_and(|now| now.doc == entry.doc);
        Some(Step { url: entry.url.clone(), index, same_document: same.then_some(entry.key) })
    }

    pub fn reload(&self) -> Option<(Url, Visit)> {
        Some((self.url()?.clone(), Visit::At(self.pos)))
    }

    /// Moves to an entry of the page that is showing.
    pub fn traverse(&mut self, index: usize) {
        if index < self.history.len() {
            self.pos = index;
        }
    }

    /// The page changed its address by itself.
    pub fn change_address(&mut self, url: Url, key: u32, replace: bool) {
        let Some(doc) = self.history.get(self.pos).map(|e| e.doc) else { return };
        let entry = Entry { url, doc, key };
        if replace {
            self.history[self.pos] = entry;
        } else {
            self.history.truncate(self.pos + 1);
            self.history.push(entry);
            self.pos += 1;
        }
    }

    /// Marks a load as started and returns its number.
    pub fn start(&mut self) -> u64 {
        self.seq += 1;
        self.loading = true;
        self.seq
    }

    /// Ends a load that did not produce a page, such as a download.
    pub fn cancel(&mut self, seq: u64) -> bool {
        if seq != self.seq {
            return false;
        }
        self.loading = false;
        true
    }

    /// Records a finished load. Returns false if a newer one replaced it.
    pub fn commit(&mut self, seq: u64, url: Url, visit: Visit) -> bool {
        if seq != self.seq {
            return false;
        }
        self.loading = false;
        let entry = Entry { url, doc: seq, key: 0 };
        match visit {
            Visit::At(i) if i < self.history.len() => {
                self.history[i] = entry;
                self.pos = i;
            }
            _ => {
                if !self.history.is_empty() {
                    self.history.truncate(self.pos + 1);
                }
                self.history.push(entry);
                self.pos = self.history.len() - 1;
            }
        }
        true
    }
}

#[derive(Debug, Default)]
pub struct Tabs {
    list: Vec<Tab>,
    active: usize,
    next_id: u64,
}

impl Tabs {
    /// Opens an empty tab, makes it active and returns its id.
    pub fn open(&mut self) -> u64 {
        self.next_id += 1;
        self.list.push(Tab {
            id: self.next_id,
            title: "New tab".into(),
            loading: false,
            private: false,
            history: Vec::new(),
            pos: 0,
            seq: 0,
        });
        self.active = self.list.len() - 1;
        self.next_id
    }

    pub fn close(&mut self, id: u64) {
        if let Some(i) = self.list.iter().position(|t| t.id == id) {
            self.list.remove(i);
            if self.active > i || self.active == self.list.len() {
                self.active = self.active.saturating_sub(1);
            }
        }
    }

    pub fn select(&mut self, id: u64) {
        if let Some(i) = self.list.iter().position(|t| t.id == id) {
            self.active = i;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tab> {
        self.list.iter()
    }

    pub fn active(&self) -> Option<&Tab> {
        self.list.get(self.active)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Tab> {
        self.list.iter_mut().find(|t| t.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn history_goes_back_and_drops_forward_entries() {
        let mut tabs = Tabs::default();
        let id = tabs.open();
        let tab = tabs.get_mut(id).unwrap();
        for u in ["http://a/", "http://b/"] {
            let seq = tab.start();
            assert!(tab.commit(seq, url(u), Visit::New));
        }
        let back = tab.step(-1).unwrap();
        assert_eq!(back.same_document, None);
        let seq = tab.start();
        tab.commit(seq, back.url, Visit::At(back.index));
        assert_eq!(tab.url().unwrap().as_str(), "http://a/");
        assert!(tab.step(1).is_some());
        let seq = tab.start();
        tab.commit(seq, url("http://c/"), Visit::New);
        assert!(tab.step(1).is_none());
        tab.change_address(url("http://c/#d"), 1, false);
        assert_eq!(tab.step(-1).unwrap().same_document, Some(0));
    }

    #[test]
    fn stale_load_is_ignored() {
        let mut tabs = Tabs::default();
        let id = tabs.open();
        let tab = tabs.get_mut(id).unwrap();
        let old = tab.start();
        tab.start();
        assert!(!tab.commit(old, url("http://old/"), Visit::New));
        assert!(tab.url().is_none());
    }

    #[test]
    fn closing_keeps_a_valid_active_tab() {
        let mut tabs = Tabs::default();
        let (a, b, c) = (tabs.open(), tabs.open(), tabs.open());
        tabs.close(c);
        assert_eq!(tabs.active().unwrap().id, b);
        tabs.close(a);
        assert_eq!(tabs.active().unwrap().id, b);
        tabs.close(b);
        assert!(tabs.active().is_none());
    }
}
