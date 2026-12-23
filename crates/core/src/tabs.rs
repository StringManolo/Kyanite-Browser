//! Tabs and per-tab history. No UI here.

use url::Url;

/// What a load does to the history once it succeeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visit {
    New,
    /// Back, forward and reload: move to this history entry.
    At(usize),
}

#[derive(Debug)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub loading: bool,
    history: Vec<Url>,
    pos: usize,
    /// Number of the latest load; older replies are ignored.
    seq: u64,
}

impl Tab {
    pub fn url(&self) -> Option<&Url> {
        self.history.get(self.pos)
    }

    pub fn back(&self) -> Option<(Url, Visit)> {
        let i = self.pos.checked_sub(1)?;
        Some((self.history.get(i)?.clone(), Visit::At(i)))
    }

    pub fn forward(&self) -> Option<(Url, Visit)> {
        let i = self.pos + 1;
        Some((self.history.get(i)?.clone(), Visit::At(i)))
    }

    pub fn reload(&self) -> Option<(Url, Visit)> {
        Some((self.url()?.clone(), Visit::At(self.pos)))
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
        match visit {
            Visit::At(i) if i < self.history.len() => {
                self.history[i] = url;
                self.pos = i;
            }
            _ => {
                if !self.history.is_empty() {
                    self.history.truncate(self.pos + 1);
                }
                self.history.push(url);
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
            title: "Nueva pestaña".into(),
            loading: false,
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
        let (back, visit) = tab.back().unwrap();
        let seq = tab.start();
        tab.commit(seq, back, visit);
        assert_eq!(tab.url().unwrap().as_str(), "http://a/");
        assert!(tab.forward().is_some());
        let seq = tab.start();
        tab.commit(seq, url("http://c/"), Visit::New);
        assert!(tab.forward().is_none());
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
