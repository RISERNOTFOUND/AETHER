//! Validated, persisted UI preferences (`ui.*` keys in the settings table).
//!
//! The chrome UI can only ask Rust to store keys listed here, with values that pass
//! validation, so a compromised page or a bug in the UI cannot persist arbitrary data.

pub const PREFIX: &str = "ui.";
pub const MAX_WALLPAPER_BYTES: usize = 1_500_000;
pub const MAX_NOTES_BYTES: usize = 20_000;
pub const WALLPAPER_KEY: &str = "ui.wallpaper";

pub const SIDEBAR_SECTIONS: &[&str] = &[
    "bookmarks", "history", "downloads", "notes", "privacy", "resources", "workspaces", "reading", "generate", "veil", "radar",
];

/// (key, default). Every key is validated by `validate`.
pub const DEFAULTS: &[(&str, &str)] = &[
    ("ui.accent", "#3b82f6"),
    ("ui.density", "comfortable"),
    ("ui.motion", "full"),
    ("ui.motion_speed", "1"),
    ("ui.tab_style", "rounded"),
    ("ui.radius", "standard"),
    ("ui.sidebar_open", "false"),
    ("ui.sidebar_side", "left"),
    ("ui.sidebar_width", "300"),
    ("ui.sidebar_section", "bookmarks"),
    ("ui.startup_anim", "true"),
    ("ui.search_suggest", "true"),
    ("search.engine", "ddg"),
    ("ui.nt_clock", "true"),
    ("ui.nt_shortcuts", "true"),
    ("ui.nt_recent", "true"),
    ("ui.nt_bookmarks", "true"),
    ("ui.nt_privacy_stats", "false"),
    ("ui.fingerprint_mode", "false"),
    ("ui.nt_downloads", "false"),
    ("ui.download_dir", ""),
    ("ui.restore_session", "false"),
    ("ui.hibernate_inactive", "false"),
    ("ui.nt_layout", "centered"),
    ("ui.wallpaper", "aurora"),
    ("ui.notes", ""),
];

fn is_bool(v: &str) -> bool {
    v == "true" || v == "false"
}

fn is_hex_colour(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn validate(key: &str, value: &str) -> Result<(), String> {
    if key == "search.engine" {
        return if ["ddg", "g", "b", "brave", "startpage", "ecosia", "qwant", "mojeek", "yahoo", "yandex", "kagi", "searxng"].contains(&value) { Ok(()) } else { Err("Unknown search engine".into()) };
    }
    let one_of = |opts: &[&str]| {
        if opts.contains(&value) {
            Ok(())
        } else {
            Err(format!("Invalid value for {key}"))
        }
    };
    match key {
        "ui.accent" => {
            if is_hex_colour(value) { Ok(()) } else { Err("Accent must be a #rrggbb colour".into()) }
        }
        "ui.density" => one_of(&["comfortable", "compact"]),
        "ui.motion" => one_of(&["full", "reduced", "off"]),
        "ui.motion_speed" => one_of(&["0.5", "0.75", "1", "1.25", "1.5"]),
        "ui.tab_style" => one_of(&["rounded", "flat"]),
        "ui.radius" => one_of(&["sharp", "standard", "pill"]),
        "ui.sidebar_side" => one_of(&["left", "right"]),
        "ui.nt_layout" => one_of(&["centered", "compact"]),
        "ui.sidebar_section" => one_of(SIDEBAR_SECTIONS),
        "ui.sidebar_open" | "ui.startup_anim" | "ui.search_suggest" | "ui.nt_clock"
        | "ui.nt_shortcuts" | "ui.nt_recent" | "ui.nt_bookmarks"
        | "ui.nt_privacy_stats" | "ui.nt_downloads" | "ui.fingerprint_mode" | "ui.restore_session" | "ui.hibernate_inactive" => {
            if is_bool(value) { Ok(()) } else { Err(format!("{key} must be true or false")) }
        }
        "ui.sidebar_width" => match value.parse::<u32>() {
            Ok(w) if (220..=520).contains(&w) => Ok(()),
            _ => Err("Sidebar width must be between 220 and 520".into()),
        },
        "ui.wallpaper" => {
            if matches!(value, "none" | "aurora" | "midnight" | "grid") {
                return Ok(());
            }
            let ok_prefix = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"]
                .iter()
                .any(|p| value.starts_with(p));
            if !ok_prefix {
                return Err("Wallpaper must be a preset or a local PNG/JPEG/WebP image".into());
            }
            if value.len() > MAX_WALLPAPER_BYTES {
                return Err("Wallpaper image is too large (limit about 1.5 MB)".into());
            }
            Ok(())
        }
        "ui.download_dir" => {
            if value.len() <= 1024 && !value.contains('\0') { Ok(()) } else { Err("Invalid download folder".into()) }
        }
        "ui.notes" => {
            if value.len() <= MAX_NOTES_BYTES { Ok(()) } else { Err("Notes are limited to 20 000 bytes".into()) }
        }
        _ => Err(format!("Unknown preference {key}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        for (k, v) in DEFAULTS {
            assert!(validate(k, v).is_ok(), "default for {k} must validate");
        }
    }

    #[test]
    fn rejects_bad_values() {
        assert!(validate("ui.accent", "red").is_err());
        assert!(validate("ui.accent", "#12345g").is_err());
        assert!(validate("ui.accent", "#00ffcc").is_ok());
        assert!(validate("ui.sidebar_width", "100").is_err());
        assert!(validate("ui.sidebar_width", "abc").is_err());
        assert!(validate("ui.sidebar_width", "400").is_ok());
        assert!(validate("ui.motion", "sometimes").is_err());
        assert!(validate("ui.unknown", "x").is_err());
        assert!(validate("theme", "oled").is_err(), "core settings are not UI prefs");
    }

    #[test]
    fn wallpaper_rules() {
        assert!(validate("ui.wallpaper", "https://evil.example/x.png").is_err());
        assert!(validate("ui.wallpaper", "data:text/html;base64,AAAA").is_err());
        assert!(validate("ui.wallpaper", "data:image/svg+xml;base64,AAAA").is_err());
        assert!(validate("ui.wallpaper", "data:image/png;base64,AAAA").is_ok());
        let huge = format!("data:image/png;base64,{}", "A".repeat(MAX_WALLPAPER_BYTES));
        assert!(validate("ui.wallpaper", &huge).is_err());
    }
}
