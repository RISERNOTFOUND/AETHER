use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PermissionKind {
    Camera,
    Microphone,
    Geolocation,
    Notifications,
    Popups,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionState {
    Ask,
    Allow,
    Deny,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionStore {
    sites: HashMap<String, HashMap<PermissionKind, PermissionState>>,
}

impl PermissionStore {
    pub fn get(&self, origin: &str, kind: PermissionKind) -> PermissionState {
        self.sites
            .get(origin)
            .and_then(|m| m.get(&kind))
            .copied()
            .unwrap_or(PermissionState::Ask)
    }

    pub fn set(&mut self, origin: String, kind: PermissionKind, state: PermissionState) {
        self.sites.entry(origin).or_default().insert(kind, state);
    }

    pub fn all_for_origin(&self, origin: &str) -> HashMap<PermissionKind, PermissionState> {
        self.sites.get(origin).cloned().unwrap_or_default()
    }

    pub fn clear_origin(&mut self, origin: &str) {
        self.sites.remove(origin);
    }
}
