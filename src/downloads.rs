//! Download path handling.

use std::path::{Path, PathBuf};

/// WebView2 does not avoid overwriting existing files when a download is
/// auto-handled, so pick `name (1).ext`, `name (2).ext`, ... instead.
pub fn unique_path(wanted: &Path) -> PathBuf {
    if !wanted.exists() {
        return wanted.to_path_buf();
    }
    let parent = wanted.parent().unwrap_or_else(|| Path::new(""));
    let stem = wanted
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".to_string());
    let ext = wanted.extension().map(|e| e.to_string_lossy().into_owned());
    for n in 1..1000 {
        let name = match &ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    wanted.to_path_buf()
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_free_name() {
        let dir = std::env::temp_dir().join(format!("aether-dl-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.zip");
        assert_eq!(unique_path(&f), f);
        std::fs::write(&f, b"x").unwrap();
        assert_eq!(unique_path(&f), dir.join("a (1).zip"));
        std::fs::write(dir.join("a (1).zip"), b"x").unwrap();
        assert_eq!(unique_path(&f), dir.join("a (2).zip"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
