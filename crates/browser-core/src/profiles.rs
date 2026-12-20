use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub persistent: bool,
}

impl Profile {
    pub fn new(name: impl Into<String>) -> Self {
        Self { id: Uuid::new_v4().to_string(), name: name.into(), persistent: true }
    }

    pub fn max() -> Self {
        Self { id: "max-session".into(), name: "AETHER MAX".into(), persistent: false }
    }
}

pub fn profile_dir(root: &Path, profile: &Profile) -> PathBuf {
    if profile.persistent { root.join("profiles").join(&profile.id) } else { root.join("max").join(&profile.id) }
}

pub fn database_path(root: &Path, profile: &Profile) -> PathBuf {
    profile_dir(root, profile).join("aether.db")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_and_max_paths_are_separate() {
        let root = Path::new("C:/Aether");
        let normal = Profile::new("Default");
        assert!(database_path(root, &normal).to_string_lossy().contains("profiles"));
        assert!(database_path(root, &Profile::max()).to_string_lossy().contains("max"));
        assert_ne!(profile_dir(root, &normal), profile_dir(root, &Profile::max()));
    }
}
