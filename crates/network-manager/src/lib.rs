use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub https_first: bool,
    pub doh_enabled: bool,
    pub doh_provider: String,
    pub search_engine_url: String,
}

/// Built-in providers are deliberately data-only: navigation still goes
/// through the same URL validation and HTTPS-first pipeline.
pub const SEARCH_PROVIDERS: &[(&str, &str, &str)] = &[
    ("g", "Google", "https://www.google.com/search?q="),
    ("b", "Bing", "https://www.bing.com/search?q="),
    ("ddg", "DuckDuckGo", "https://duckduckgo.com/?q="),
    ("brave", "Brave Search", "https://search.brave.com/search?q="),
    ("startpage", "Startpage", "https://www.startpage.com/sp/search?query="),
    ("ecosia", "Ecosia", "https://www.ecosia.org/search?q="),
    ("qwant", "Qwant", "https://www.qwant.com/?q="),
    ("mojeek", "Mojeek", "https://www.mojeek.com/search?q="),
    ("yahoo", "Yahoo", "https://search.yahoo.com/search?p="),
    ("yandex", "Yandex", "https://yandex.com/search/?text="),
    ("kagi", "Kagi", "https://kagi.com/search?q="),
    ("searxng", "SearXNG", "https://searx.be/search?q="),
    ("wiki", "Wikipedia", "https://en.wikipedia.org/w/index.php?search="),
    ("yt", "YouTube", "https://www.youtube.com/results?search_query="),
    ("gh", "GitHub", "https://github.com/search?q="),
    ("reddit", "Reddit", "https://www.reddit.com/search/?q="),
    ("so", "Stack Overflow", "https://stackoverflow.com/search?q="),
    ("scholar", "Google Scholar", "https://scholar.google.com/scholar?q="),
];

pub fn search_provider(shortcut: &str) -> Option<(&'static str, &'static str)> {
    SEARCH_PROVIDERS.iter().find(|(key, _, _)| *key == shortcut).map(|(_, name, url)| (*name, *url))
}

pub fn build_search_url(shortcut: &str, query: &str) -> Option<String> {
    let (_, base) = search_provider(shortcut)?;
    let encoded: String = url::form_urlencoded::byte_serialize(query.trim().as_bytes()).collect();
    Some(format!("{base}{encoded}"))
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            https_first: true,
            doh_enabled: false,
            doh_provider: "https://cloudflare-dns.com/dns-query".to_string(),
            search_engine_url: "https://duckduckgo.com/?q=".to_string(),
        }
    }
}

/// Validates and normalizes user input from the address bar.
/// Blocks dangerous schemes (like `javascript:` or unintended `file://`)
/// and upgrades `http://` to `https://` when `https_first` is enabled.
pub fn resolve_address_input(input: &str, config: &NetworkConfig) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".to_string());
    }

    if trimmed.starts_with("aether://") {
        return Ok(trimmed.to_string());
    }

    let lower = trimmed.to_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("data:") || lower.starts_with("vbscript:") {
        return Err("Blocked potentially unsafe URL scheme".to_string());
    }

    if lower.starts_with("file://") {
        return Err("Direct file:// navigation is restricted for security".to_string());
    }

    // Bang shortcuts keep provider selection local and require no remote API.
    if let Some((shortcut, query)) = trimmed.strip_prefix('!').and_then(|rest| rest.split_once(' ')) {
        if let Some(url) = build_search_url(&shortcut.to_ascii_lowercase(), query) {
            return Ok(url);
        }
    }

    // If it already has http:// or https://
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let mut parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URL: {e}"))?;
        if config.https_first && parsed.scheme() == "http" {
            let _ = parsed.set_scheme("https");
        }
        return Ok(parsed.to_string());
    }

    // Heuristic: if it contains a dot and no spaces, treat as domain
    if !trimmed.contains(' ') && trimmed.contains('.') {
        let candidate = format!("https://{trimmed}");
        if let Ok(parsed) = Url::parse(&candidate) {
            return Ok(parsed.to_string());
        }
    }

    // Otherwise, treat as a search query
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    Ok(format!("{}{}", config.search_engine_url, encoded))
}

/// True for schemes that must never be loaded as a top-level navigation
/// initiated by a web page (or the address bar).
pub fn is_blocked_navigation_scheme(url: &str) -> bool {
    let lower = url.trim_start().to_ascii_lowercase();
    ["javascript:", "vbscript:", "file:"]
        .iter()
        .any(|p| lower.starts_with(p))
}

/// HTTPS-first for navigations that did not come from the address bar
/// (link clicks, redirects, `window.open`). Returns the `https://` URL to load
/// instead, or `None` when the URL should be left alone.
///
/// Local and private targets are never upgraded: localhost, single-label
/// hosts, `.local`/`.localhost`, IP literals and URLs with an explicit port.
pub fn upgrade_navigation(url: &str, config: &NetworkConfig) -> Option<String> {
    if !config.https_first {
        return None;
    }
    let mut parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "http" || parsed.port().is_some() {
        return None;
    }
    match parsed.host()? {
        url::Host::Domain(d) => {
            let d = d.to_ascii_lowercase();
            if !d.contains('.') || d == "localhost" || d.ends_with(".local") || d.ends_with(".localhost") {
                return None;
            }
        }
        _ => return None,
    }
    parsed.set_scheme("https").ok()?;
    Some(parsed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_https_upgrade_and_search() {
        let cfg = NetworkConfig::default();
        assert_eq!(
            resolve_address_input("http://example.com", &cfg).unwrap(),
            "https://example.com/"
        );
        assert_eq!(
            resolve_address_input("example.org", &cfg).unwrap(),
            "https://example.org/"
        );
        assert!(resolve_address_input("rust browser", &cfg)
            .unwrap()
            .starts_with("https://duckduckgo.com/?q=rust+browser"));
        assert!(resolve_address_input("javascript:alert(1)", &cfg).is_err());
        assert!(resolve_address_input("file:///C:/Windows", &cfg).is_err());
        assert_eq!(resolve_address_input("!wiki rust", &cfg).unwrap(), "https://en.wikipedia.org/w/index.php?search=rust");
        assert_eq!(build_search_url("gh", "rust browser"), Some("https://github.com/search?q=rust+browser".to_string()));
    }

    #[test]
    fn navigation_upgrade_rules() {
        let cfg = NetworkConfig::default();
        assert_eq!(
            upgrade_navigation("http://example.com/a?b=1", &cfg).as_deref(),
            Some("https://example.com/a?b=1")
        );
        assert!(upgrade_navigation("https://example.com/", &cfg).is_none());
        assert!(upgrade_navigation("http://localhost/", &cfg).is_none());
        assert!(upgrade_navigation("http://router/", &cfg).is_none());
        assert!(upgrade_navigation("http://192.168.1.1/", &cfg).is_none());
        assert!(upgrade_navigation("http://example.com:8080/", &cfg).is_none());
        assert!(upgrade_navigation("http://printer.local/", &cfg).is_none());
        let off = NetworkConfig { https_first: false, ..NetworkConfig::default() };
        assert!(upgrade_navigation("http://example.com/", &off).is_none());
    }

    #[test]
    fn dangerous_schemes() {
        assert!(is_blocked_navigation_scheme("javascript:alert(1)"));
        assert!(is_blocked_navigation_scheme("  FILE:///C:/x"));
        assert!(!is_blocked_navigation_scheme("https://example.com"));
    }
}
