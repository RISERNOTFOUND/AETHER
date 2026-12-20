use adblock::engine::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyStats {
    pub trackers_blocked: u64,
    pub https_upgrades: u64,
    pub filtering_enabled: bool,
    pub exceptions: Vec<String>,
    pub custom_rules: usize,
    pub bundled_rules: usize,
}

pub struct PrivacyEngine {
    engine: Engine,
    pub filtering_enabled: bool,
    /// Sites (host names) where filtering is switched off, including their subdomains.
    pub exceptions: Vec<String>,
    custom_rules: usize,
    user_rules: String,
    bundled: bool,
    bundled_rules: usize,
    blocked_count: Arc<AtomicU64>,
    https_upgrades: Arc<AtomicU64>,
}

/// The default lists Brave's blocker uses (EasyList, EasyPrivacy, uBlock, Brave). See lists/README.md.
const BUNDLED_LISTS: &[&str] = &[
    include_str!("../lists/easylist.txt"),
    include_str!("../lists/easyprivacy.txt"),
    include_str!("../lists/ubo-filters.txt"),
    include_str!("../lists/ubo-privacy.txt"),
    include_str!("../lists/ubo-unbreak.txt"),
    include_str!("../lists/brave-specific.txt"),
    include_str!("../lists/brave-unbreak.txt"),
];

const DEFAULT_FILTER_RULES: &[&str] = &[
    "||doubleclick.net^",
    "||googlesyndication.com^",
    "||google-analytics.com^",
    "||googletagmanager.com^",
    "||facebook.net^",
    "||connect.facebook.net^",
    "||ads.twitter.com^",
    "||analytics.twitter.com^",
    "||adservice.google.com^",
    "||pagead2.googlesyndication.com^",
    "||scorecardresearch.com^",
    "||quantserve.com^",
    "||outbrain.com^",
    "||taboola.com^",
    "||criteo.com^",
    "||pubmatic.com^",
    "||rubiconproject.com^",
    "||openx.net^",
    "||hotjar.com^",
    "||mixpanel.com^",
    "||segment.io^",
    "||amplitude.com^",
    // More ad networks, social and analytics trackers
    "||amazon-adsystem.com^",
    "||adnxs.com^",
    "||adsrvr.org^",
    "||moatads.com^",
    "||advertising.com^",
    "||casalemedia.com^",
    "||33across.com^",
    "||smartadserver.com^",
    "||bidswitch.net^",
    "||sharethrough.com^",
    "||yieldmo.com^",
    "||adform.net^",
    "||mgid.com^",
    "||revcontent.com^",
    "||exoclick.com^",
    "||ads-twitter.com^",
    "||ads.linkedin.com^",
    "||px.ads.linkedin.com^",
    "||analytics.tiktok.com^",
    "||ads.tiktok.com^",
    "||facebook.com/tr^",
    "||bat.bing.com^",
    "||clarity.ms^",
    "||fullstory.com^",
    "||crazyegg.com^",
    // YouTube & Google Ads
    "||googleadservices.com^",
    "||ads.youtube.com^",
    "||s0.2mdn.net^",
    "||static.doubleclick.net^",
    "||ad.doubleclick.net^",
    "||youtube.com/api/stats/ads^",
    "||youtube.com/pagead/^",
    "||youtube.com/ptracking^",
    "||youtube.com/get_midroll_info^",
    "||youtube.com/youtubei/v1/player/ad_break^",
    "||youtube.com/csi_204^*ad^",
    "||googlevideo.com/videoplayback*&oad=",
    "||googlevideo.com/videoplayback*&ctier=L",
];

impl PrivacyEngine {
    fn rebuild(&mut self) {
        let mut set = FilterSet::new(false);
        set.add_filter_list(DEFAULT_FILTER_RULES.join("\n"), ParseOptions::default());
        if self.bundled {
            for list in BUNDLED_LISTS {
                set.add_filter_list(list.to_string(), ParseOptions::default());
            }
        }
        set.add_filter_list(self.user_rules.clone(), ParseOptions::default());
        self.engine = Engine::new_with_filter_set(set);
    }

    fn count(text: &str) -> usize {
        text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('!') && !l.starts_with('[')).count()
    }

    /// Loads the bundled Brave-style lists. Slow (hundreds of thousands of rules), so it is
    /// called once at app start rather than in `new`.
    pub fn load_bundled_lists(&mut self) {
        self.bundled = true;
        self.bundled_rules = BUNDLED_LISTS.iter().map(|l| Self::count(l)).sum();
        self.rebuild();
    }

    /// Replaces the user-supplied filter list (Adblock Plus syntax).
    /// Network rules apply; cosmetic rules (`##`) are parsed but not applied yet.
    pub fn set_custom_rules(&mut self, rules: &str) {
        self.user_rules = rules.to_string();
        self.custom_rules = Self::count(rules);
        self.rebuild();
    }

    pub fn new(custom_rules: Option<&str>) -> Self {
        let mut filter_set = FilterSet::new(false);
        let default_list = DEFAULT_FILTER_RULES.join("\n");
        filter_set.add_filter_list(default_list, ParseOptions::default());
        if let Some(rules) = custom_rules {
            filter_set.add_filter_list(rules.to_string(), ParseOptions::default());
        }
        let engine = Engine::new_with_filter_set(filter_set);
        Self {
            engine,
            filtering_enabled: true,
            exceptions: Vec::new(),
            custom_rules: 0,
            user_rules: String::new(),
            bundled: false,
            bundled_rules: 0,
            blocked_count: Arc::new(AtomicU64::new(0)),
            https_upgrades: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str) -> bool {
        if !self.filtering_enabled || self.is_excepted(source_url) {
            return false;
        }
        if let Ok(req) = Request::new(url, source_url, request_type, "") {
            let result = self.engine.check_network_request(&req);
            if result.filter.is_some() {
                self.blocked_count.fetch_add(1, Ordering::Relaxed);
                return true;
            }
        }
        false
    }

    /// Lower-case host of an http(s) URL, without port or credentials.
    pub fn host_of(url: &str) -> Option<String> {
        let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
        let auth = rest.split(['/', '?', '#']).next()?;
        let host = auth.rsplit('@').next()?.split(':').next()?.to_ascii_lowercase();
        (!host.is_empty()).then_some(host)
    }

    pub fn is_excepted(&self, page_url: &str) -> bool {
        Self::host_of(page_url).is_some_and(|h| {
            self.exceptions.iter().any(|e| h == *e || h.ends_with(&format!(".{e}")))
        })
    }

    /// Number of built-in filter rules loaded into the engine.
    pub fn built_in_rule_count() -> usize {
        DEFAULT_FILTER_RULES.len()
    }

    pub fn record_https_upgrade(&self) {
        self.https_upgrades.fetch_add(1, Ordering::Relaxed);
    }

    pub fn stats(&self) -> PrivacyStats {
        PrivacyStats {
            trackers_blocked: self.blocked_count.load(Ordering::Relaxed),
            https_upgrades: self.https_upgrades.load(Ordering::Relaxed),
            filtering_enabled: self.filtering_enabled,
            exceptions: self.exceptions.clone(),
            custom_rules: self.custom_rules,
            bundled_rules: self.bundled_rules,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn exceptions_cover_subdomains_only() {
        let mut e = super::PrivacyEngine::new(None);
        e.exceptions.push("example.com".into());
        assert!(e.is_excepted("https://www.example.com/a"));
        assert!(e.is_excepted("http://example.com:8080/"));
        assert!(!e.is_excepted("https://notexample.com/"));
        assert!(!e.should_block("https://doubleclick.net/x.js", "https://example.com/", "script"));
    }

    use super::*;

    #[test]
    fn test_tracker_blocking() {
        let engine = PrivacyEngine::new(None);
        assert!(engine.should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script"
        ));
        assert!(!engine.should_block(
            "https://example.com/app.js",
            "https://example.com/",
            "script"
        ));
        assert_eq!(engine.stats().trackers_blocked, 1);
    }
}
