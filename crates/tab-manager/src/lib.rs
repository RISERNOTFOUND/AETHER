use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_loading: bool,
    pub is_suspended: bool,
    pub is_private: bool,
    pub last_active_unix: i64,
    /// Absolute http(s) favicon URL reported by the page, if any.
    #[serde(default)]
    pub favicon: Option<String>,
    #[serde(default)]
    pub can_go_back: bool,
    #[serde(default)]
    pub can_go_forward: bool,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Debug, Default)]
pub struct TabManager {
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub recently_closed: Vec<Tab>,
}

impl TabManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, id: &str) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn active(&self) -> Option<&Tab> {
        let id = self.active_tab_id.as_deref()?;
        self.get(id)
    }

    fn pinned_count(&self) -> usize {
        self.tabs.iter().filter(|t| t.pinned).count()
    }

    /// Pins or unpins a tab. Pinned tabs always form a block at the start of the strip.
    pub fn set_pinned(&mut self, id: &str, pinned: bool) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else { return false };
        if self.tabs[pos].pinned == pinned {
            return true;
        }
        let mut tab = self.tabs.remove(pos);
        tab.pinned = pinned;
        let block = self.pinned_count();
        // Pinned: end of the pinned block. Unpinned: first slot after the block.
        self.tabs.insert(block, tab);
        true
    }

    /// Moves a tab to `to` (index in the final order). A pinned tab cannot leave the pinned
    /// block and an unpinned tab cannot enter it.
    pub fn move_tab(&mut self, id: &str, to: usize) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else { return false };
        let tab = self.tabs.remove(pos);
        let block = self.pinned_count();
        let (lo, hi) = if tab.pinned { (0, block) } else { (block, self.tabs.len()) };
        let to = to.clamp(lo, hi);
        self.tabs.insert(to, tab);
        true
    }

    /// Opens a copy of `id` right after it and makes it active.
    pub fn duplicate(&mut self, id: &str) -> Option<Tab> {
        let src = self.get(id)?.clone();
        let mut copy = self.create_tab(&src.url, &src.title, src.is_private);
        let pos = self.tabs.iter().position(|t| t.id == src.id)? + 1;
        let new_pos = self.tabs.iter().position(|t| t.id == copy.id)?;
        let tab = self.tabs.remove(new_pos);
        let pos = pos.max(self.pinned_count());
        self.tabs.insert(pos.min(self.tabs.len()), tab);
        copy.favicon = src.favicon.clone();
        if let Some(t) = self.get_mut(&copy.id) {
            t.favicon = src.favicon;
        }
        Some(copy)
    }

    /// Closes every unpinned tab except `keep`; returns the closed ids.
    pub fn close_others(&mut self, keep: &str) -> Vec<String> {
        let ids: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| t.id != keep && !t.pinned)
            .map(|t| t.id.clone())
            .collect();
        for id in &ids {
            self.close_tab(id);
        }
        if self.get(keep).is_some() {
            self.active_tab_id = Some(keep.to_string());
        }
        ids
    }

    pub fn create_tab(&mut self, url: &str, title: &str, is_private: bool) -> Tab {
        let tab = Tab {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            url: url.to_string(),
            is_loading: false,
            is_suspended: false,
            is_private,
            last_active_unix: chrono::Utc::now().timestamp(),
            favicon: None,
            can_go_back: false,
            can_go_forward: false,
            pinned: false,
        };
        self.active_tab_id = Some(tab.id.clone());
        self.tabs.push(tab.clone());
        tab
    }

    pub fn close_tab(&mut self, id: &str) -> Option<Tab> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if !removed.is_private {
                self.recently_closed.push(removed.clone());
                if self.recently_closed.len() > 20 {
                    self.recently_closed.remove(0);
                }
            }
            if self.active_tab_id.as_deref() == Some(id) {
                self.active_tab_id = self
                    .tabs
                    .get(pos.saturating_sub(1))
                    .or_else(|| self.tabs.first())
                    .map(|t| t.id.clone());
            }
            return Some(removed);
        }
        None
    }

    pub fn restore_last_closed(&mut self) -> Option<Tab> {
        if let Some(mut tab) = self.recently_closed.pop() {
            tab.last_active_unix = chrono::Utc::now().timestamp();
            tab.is_suspended = false;
            self.active_tab_id = Some(tab.id.clone());
            self.tabs.push(tab.clone());
            return Some(tab);
        }
        None
    }

    pub fn set_active(&mut self, id: &str) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.is_suspended = false;
            tab.last_active_unix = chrono::Utc::now().timestamp();
            self.active_tab_id = Some(id.to_string());
        }
    }

    pub fn duplicate_urls(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut dups = Vec::new();
        for tab in &self.tabs {
            if !seen.insert(tab.url.clone()) && !dups.contains(&tab.url) {
                dups.push(tab.url.clone());
            }
        }
        dups
    }

    /// Marks one tab hibernated. Identity, URL, title and favicon stay on the tab record.
    /// The active, pinned, private, internal and already-hibernated tabs are refused.
    pub fn hibernate(&mut self, id: &str) -> bool {
        let active = self.active_tab_id.clone();
        match self.tabs.iter_mut().find(|t| t.id == id) {
            Some(t) if active.as_deref() != Some(id) && !t.is_suspended && !t.pinned && !t.is_private && !t.url.starts_with("aether://") => {
                t.is_suspended = true;
                true
            }
            _ => false,
        }
    }

    pub fn suspend_inactive(&mut self, threshold_secs: i64) -> Vec<String> {
        let now = chrono::Utc::now().timestamp();
        let active = self.active_tab_id.clone();
        let mut suspended = Vec::new();
        for tab in &mut self.tabs {
            if Some(&tab.id) != active.as_ref()
                && !tab.is_suspended
                && !tab.pinned
                && !tab.is_private
                && !tab.url.starts_with("aether://")
                && (now - tab.last_active_unix) >= threshold_secs
            {
                tab.is_suspended = true;
                suspended.push(tab.id.clone());
            }
        }
        suspended
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_close_restore_roundtrip() {
        let mut m = TabManager::new();
        let a = m.create_tab("https://a.example/", "A", false);
        let b = m.create_tab("https://b.example/", "B", false);
        assert_eq!(m.active_tab_id.as_deref(), Some(b.id.as_str()));
        m.close_tab(&b.id);
        assert_eq!(m.active_tab_id.as_deref(), Some(a.id.as_str()));
        let restored = m.restore_last_closed().unwrap();
        assert_eq!(restored.url, "https://b.example/");
        assert_eq!(m.tabs.len(), 2);
    }

    #[test]
    fn private_tabs_are_not_remembered_when_closed() {
        let mut m = TabManager::new();
        let p = m.create_tab("https://p.example/", "P", true);
        m.close_tab(&p.id);
        assert!(m.recently_closed.is_empty());
    }

    #[test]
    fn get_mut_updates_state() {
        let mut m = TabManager::new();
        let t = m.create_tab("https://a.example/", "A", false);
        m.get_mut(&t.id).unwrap().can_go_back = true;
        assert!(m.get(&t.id).unwrap().can_go_back);
        assert!(m.active().is_some());
    }

    fn ids(m: &TabManager) -> Vec<String> {
        m.tabs.iter().map(|t| t.title.clone()).collect()
    }

    fn three() -> (TabManager, Vec<String>) {
        let mut m = TabManager::new();
        let a = m.create_tab("https://a/", "A", false).id;
        let b = m.create_tab("https://b/", "B", false).id;
        let c = m.create_tab("https://c/", "C", false).id;
        (m, vec![a, b, c])
    }

    #[test]
    fn hibernate_refuses_active_and_pinned_tabs() {
        let (mut m, id) = three();
        m.set_active(&id[0]);
        m.set_pinned(&id[1], true);
        assert!(!m.hibernate(&id[0]));
        assert!(!m.hibernate(&id[1]));
        assert!(m.hibernate(&id[2]));
        assert!(!m.hibernate(&id[2]));
    }

    #[test]
    fn pinning_keeps_pinned_block_first() {
        let (mut m, id) = three();
        m.set_pinned(&id[2], true);
        assert_eq!(ids(&m), ["C", "A", "B"]);
        m.set_pinned(&id[1], true);
        assert_eq!(ids(&m), ["C", "B", "A"]);
        m.set_pinned(&id[2], false);
        assert_eq!(ids(&m), ["B", "C", "A"]);
    }

    #[test]
    fn move_respects_pinned_block() {
        let (mut m, id) = three();
        m.set_pinned(&id[0], true); // A pinned, order A B C
        assert!(m.move_tab(&id[2], 0)); // unpinned C cannot enter pinned block
        assert_eq!(ids(&m), ["A", "C", "B"]);
        assert!(m.move_tab(&id[0], 2)); // pinned A cannot leave block
        assert_eq!(ids(&m), ["A", "C", "B"]);
        assert!(m.move_tab(&id[1], 2));
        assert_eq!(ids(&m), ["A", "C", "B"]);
        assert!(!m.move_tab("missing", 0));
    }

    #[test]
    fn duplicate_goes_next_to_original_and_activates() {
        let (mut m, id) = three();
        let copy = m.duplicate(&id[0]).unwrap();
        assert_eq!(ids(&m), ["A", "A", "B", "C"]);
        assert_eq!(m.tabs[1].id, copy.id);
        assert_eq!(m.active_tab_id.as_deref(), Some(copy.id.as_str()));
        assert!(m.duplicate("missing").is_none());
    }

    #[test]
    fn close_others_keeps_pinned_and_target() {
        let (mut m, id) = three();
        m.set_pinned(&id[0], true);
        let closed = m.close_others(&id[2]);
        assert_eq!(closed, vec![id[1].clone()]);
        assert_eq!(ids(&m), ["A", "C"]);
        assert_eq!(m.active_tab_id.as_deref(), Some(id[2].as_str()));
    }
}
