//! Where AETHER keeps its data. Kept pure so it can be unit-tested.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Resolution order: `AETHER_DATA_DIR` override, `%LOCALAPPDATA%\Aether`,
/// then `./aether-data` as a last resort.
pub fn resolve_data_dir(
    override_dir: Option<OsString>,
    local_app_data: Option<OsString>,
    cwd: &Path,
) -> PathBuf {
    if let Some(d) = override_dir.filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    if let Some(d) = local_app_data.filter(|d| !d.is_empty()) {
        return PathBuf::from(d).join("Aether");
    }
    cwd.join("aether-data")
}

/// Resolve a platform data directory without reading the process environment.
/// Kept separate so macOS behavior can be unit-tested on other hosts.
pub fn resolve_platform_data_dir(
    override_dir: Option<OsString>,
    local_app_data: Option<OsString>,
    home_dir: Option<OsString>,
    target_os: &str,
    cwd: &Path,
) -> PathBuf {
    if let Some(d) = override_dir.filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    if target_os == "macos" {
        if let Some(d) = home_dir.filter(|d| !d.is_empty()) {
            return PathBuf::from(d).join("Library/Application Support/Aether");
        }
    } else if let Some(d) = local_app_data.filter(|d| !d.is_empty()) {
        return PathBuf::from(d).join("Aether");
    }
    cwd.join("aether-data")
}

pub fn data_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_platform_data_dir(
        std::env::var_os("AETHER_DATA_DIR"),
        std::env::var_os("LOCALAPPDATA"),
        std::env::var_os("HOME"),
        std::env::consts::OS,
        &cwd,
    )
}

/// Prototype builds stored `aether_data.db` in the working directory.
/// Copy it once into the new location so bookmarks and history survive.
/// The old file is left in place.
pub fn migrate_legacy_db(legacy: &Path, new_db: &Path) -> std::io::Result<bool> {
    if new_db.exists() || !legacy.is_file() {
        return Ok(false);
    }
    std::fs::copy(legacy, new_db)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_resolution_order() {
        let cwd = Path::new("C:/work");
        assert_eq!(
            resolve_data_dir(Some("D:/x".into()), Some("C:/L".into()), cwd),
            PathBuf::from("D:/x")
        );
        assert_eq!(
            resolve_data_dir(None, Some("C:/L".into()), cwd),
            PathBuf::from("C:/L").join("Aether")
        );
        assert_eq!(resolve_data_dir(None, None, cwd), cwd.join("aether-data"));
        assert_eq!(
            resolve_data_dir(Some("".into()), None, cwd),
            cwd.join("aether-data")
        );
    }

    #[test]
    fn macos_data_dir_uses_application_support() {
        let cwd = Path::new("/tmp/work");
        assert_eq!(
            resolve_platform_data_dir(None, None, Some("/Users/alice".into()), "macos", cwd),
            PathBuf::from("/Users/alice/Library/Application Support/Aether")
        );
        assert_eq!(
            resolve_platform_data_dir(
                Some("/tmp/profile".into()),
                None,
                Some("/Users/alice".into()),
                "macos",
                cwd,
            ),
            PathBuf::from("/tmp/profile")
        );
    }

    #[test]
    fn legacy_db_is_copied_once() {
        let dir = std::env::temp_dir().join(format!("aether-paths-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = dir.join("old.db");
        let new = dir.join("new.db");
        std::fs::write(&old, b"legacy").unwrap();
        assert!(migrate_legacy_db(&old, &new).unwrap());
        assert_eq!(std::fs::read(&new).unwrap(), b"legacy");
        std::fs::write(&old, b"changed").unwrap();
        assert!(!migrate_legacy_db(&old, &new).unwrap());
        assert_eq!(std::fs::read(&new).unwrap(), b"legacy");
        let _ = std::fs::remove_dir_all(dir);
    }
}
