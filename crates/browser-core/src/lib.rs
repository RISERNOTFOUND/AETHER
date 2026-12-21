pub mod prefs;
pub mod profiles;

use network_manager::NetworkConfig;
use std::collections::BTreeMap;
use permissions::PermissionStore;
use power_manager::{PowerConfig, PowerProfile};
use privacy_engine::{PrivacyEngine, PrivacyStats};
use rendering::{EngineInfo, RenderingBackend, WryBackend};
use serde::{Deserialize, Serialize};
use storage::StorageManager;
use tab_manager::TabManager;
use security_suite::{EncryptedVaultBlob, Vault, VaultEntry};
pub use profiles::{database_path, profile_dir, Profile};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsReport {
    pub app_version: &'static str,
    pub engine: EngineInfo,
    pub active_tabs: usize,
    pub suspended_tabs: usize,
    pub privacy_stats: PrivacyStats,
    pub power_profile: String,
    pub generated_at: String,
}

/// One observed request. Host names only: no paths, queries, headers, cookies or bodies.
#[derive(Debug, Clone, serde::Serialize)]
pub struct NetEntry {
    pub t_ms: u64,
    pub host: String,
    pub page: String,
    pub kind: String,
    pub blocked: bool,
    pub third_party: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct NetSnapshot {
    pub paused: bool,
    pub total: usize,
    pub blocked: usize,
    pub third_party: usize,
    pub by_type: std::collections::BTreeMap<String, usize>,
    pub top_hosts: Vec<(String, usize)>,
    pub recent: Vec<NetEntry>,
    pub all_pages: Vec<(String, String)>,
}

const NET_LOG_CAP: usize = 1000;
const SECURITY_EVENT_CAP: usize = 500;

#[derive(Debug, Clone, Serialize)]
pub struct SecurityEvent {
    pub at: String,
    pub category: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HardeningFinding {
    pub id: &'static str,
    pub title: &'static str,
    pub severity: &'static str,
    pub status: &'static str,
    pub detail: String,
    pub remediation: &'static str,
}

pub struct BrowserCore {
    pub net_log: std::collections::VecDeque<NetEntry>,
    pub net_paused: bool,
    pub tabs: TabManager,
    pub privacy: PrivacyEngine,
    pub network: NetworkConfig,
    pub power: PowerConfig,
    pub permissions: PermissionStore,
    pub storage: StorageManager,
    pub homepage: String,
    pub theme: String,
    /// Validated `ui.*` preferences (the wallpaper image is kept separately: it can be large).
    pub prefs: BTreeMap<String, String>,
    pub wallpaper: String,
    /// Ephemeral privacy mode state. Storage remains profile-scoped by the host;
    /// this flag prevents normal-history writes while MAX is active.
    pub max_active: bool,
    pub max_started_at: Option<String>,
    pub active_profile: Profile,
    pub security_events: std::collections::VecDeque<SecurityEvent>,
    pub vault: Vault,
    pub vault_blob: Option<EncryptedVaultBlob>,
}

pub const THEMES: &[&str] = &[
    "midnight", "obsidian", "graphite", "arctic", "aurora",
    "purple", "crimson", "emerald", "monochrome", "cyber",
    "oled", "light", "system",
];
const KEY_THEME: &str = "theme";
const KEY_POWER: &str = "power_profile";
const KEY_HTTPS_FIRST: &str = "https_first";
const KEY_SHIELD_EXCEPTIONS: &str = "shield_exceptions";
const KEY_SHIELD_RULES: &str = "shield_custom_rules";
const KEY_FILTERING: &str = "filtering_enabled";

impl BrowserCore {
    pub fn new(db_path: &str) -> Result<Self, String> {
        let storage = StorageManager::open(db_path).map_err(|e| format!("Storage error: {e}"))?;
        let mut tabs = TabManager::new();
        tabs.create_tab("aether://newtab", "New Tab", false);
        let mut core = Self {
            net_log: Default::default(),
            net_paused: false,
            tabs,
            privacy: PrivacyEngine::new(None),
            network: NetworkConfig::default(),
            power: PowerConfig::default(),
            permissions: PermissionStore::default(),
            storage,
            homepage: "aether://newtab".to_string(),
            theme: "midnight".to_string(),
            prefs: BTreeMap::new(),
            wallpaper: "aurora".to_string(),
            max_active: false,
            max_started_at: None,
            active_profile: Profile { id: "default".into(), name: "Default".into(), persistent: true },
            vault: Vault::new(),
            vault_blob: None,
            security_events: Default::default(),
        };
        core.load_persisted_settings();
        core.load_prefs();
        if core.pref_bool("ui.restore_session") {
            if let Ok(Some(raw)) = core.storage.get_setting("session.tabs") {
                if let Ok(urls) = serde_json::from_str::<Vec<String>>(&raw) {
                    core.tabs.tabs.clear();
                    core.tabs.active_tab_id = None;
                    for url in urls.into_iter().filter(|u| !u.starts_with("aether://") && !u.is_empty()).take(32) {
                        core.tabs.create_tab(&url, &url, false);
                    }
                    if core.tabs.tabs.is_empty() { core.tabs.create_tab("aether://newtab", "New Tab", false); }
                }
            }
        }
        Ok(core)
    }

    pub fn enter_max(&mut self) {
        self.max_active = true;
        self.max_started_at = Some(chrono::Utc::now().to_rfc3339());
    }

    pub fn exit_max(&mut self) {
        self.max_active = false;
        self.max_started_at = None;
    }

    pub fn unlock_vault(&mut self, master_password: &str) -> Result<(), String> {
        if let Some(blob) = &self.vault_blob {
            self.vault.unlock_from_blob(master_password, blob)
        } else {
            self.vault.unlock_new(master_password)
        }
    }

    pub fn add_vault_entry(&mut self, entry: VaultEntry, master_password: &str) -> Result<(), String> {
        self.vault.add_entry(entry)?;
        self.vault_blob = Some(self.vault.encrypt_blob(master_password)?);
        Ok(())
    }

    pub fn lock_vault(&mut self) { self.vault.lock(); }

    pub fn list_vault_entries(&self) -> Result<Vec<security_suite::VaultEntrySummary>, String> {
        self.vault.list_entries()
    }

    pub fn delete_vault_entry(&mut self, id: &str) -> Result<bool, String> {
        self.vault.delete_entry(id)
    }

    pub fn update_vault_entry(&mut self, entry: VaultEntry) -> Result<(), String> {
        self.vault.update_entry(entry)
    }

    pub fn vault_reused_passwords(&self) -> Result<Vec<Vec<String>>, String> {
        self.vault.find_reused_passwords()
    }

    pub fn record_security_event(&mut self, category: &str, detail: &str) {
        let clean = detail.chars().filter(|c| !c.is_control()).take(240).collect::<String>();
        if self.security_events.len() >= SECURITY_EVENT_CAP { self.security_events.pop_front(); }
        self.security_events.push_back(SecurityEvent {
            at: chrono::Utc::now().to_rfc3339(), category: category.chars().take(48).collect(), detail: clean,
        });
    }

    /// Applies settings saved by a previous run. Unknown or invalid values are ignored.
    pub fn load_persisted_settings(&mut self) {
        let get = |k: &str| self.storage.get_setting(k).ok().flatten();
        let theme = get(KEY_THEME);
        let power = get(KEY_POWER);
        let https = get(KEY_HTTPS_FIRST);
        let filtering = get(KEY_FILTERING);
        if let Some(t) = theme.filter(|t| THEMES.contains(&t.as_str())) {
            self.theme = t;
        }
        if let Some(p) = power.and_then(|p| PowerProfile::from_name(&p)) {
            self.power.apply_profile(p);
        }
        if let Some(v) = https {
            self.network.https_first = v == "true";
        }
        if let Some(v) = get(KEY_SHIELD_RULES) {
            self.privacy.set_custom_rules(&v);
        }
        if let Some(v) = get(KEY_SHIELD_EXCEPTIONS) {
            self.privacy.exceptions = v.lines().filter(|l| !l.is_empty()).map(str::to_string).collect();
        }
        if let Some(v) = filtering {
            self.privacy.filtering_enabled = v == "true";
        }
    }

    fn persist(&self, key: &str, value: &str) -> Result<(), String> {
        self.storage
            .set_setting(key, value)
            .map_err(|e| format!("Could not save setting {key}: {e}"))
    }

    pub fn set_theme(&mut self, theme: &str) -> Result<(), String> {
        if !THEMES.contains(&theme) {
            return Err(format!("Unknown theme {theme}"));
        }
        self.persist(KEY_THEME, theme)?;
        self.theme = theme.to_string();
        Ok(())
    }

    pub fn set_power_profile(&mut self, profile: PowerProfile) -> Result<(), String> {
        self.persist(KEY_POWER, profile.name())?;
        self.power.apply_profile(profile);
        Ok(())
    }

    pub fn set_https_first(&mut self, enabled: bool) -> Result<(), String> {
        self.persist(KEY_HTTPS_FIRST, &enabled.to_string())?;
        self.network.https_first = enabled;
        Ok(())
    }

    /// Adds or removes a site on which tracker filtering is off, and saves the list.
    pub fn set_shield_exception(&mut self, host: &str, allow: bool) -> Result<(), String> {
        let mut list = self.privacy.exceptions.clone();
        list.retain(|h| h != host);
        if allow {
            list.push(host.to_string());
        }
        self.persist(KEY_SHIELD_EXCEPTIONS, &list.join("\n"))?;
        self.privacy.exceptions = list;
        Ok(())
    }

    /// Saves and applies a user filter list. An empty list removes it.
    pub fn set_shield_rules(&mut self, rules: &str) -> Result<(), String> {
        if rules.len() > 4_000_000 {
            return Err("That filter list is too large (limit 4 MB).".into());
        }
        self.persist(KEY_SHIELD_RULES, rules)?;
        self.privacy.set_custom_rules(rules);
        Ok(())
    }

    /// Records one request in memory only (never saved). Called from the WebView2 request hook.
    pub fn log_request(&mut self, url: &str, page_url: &str, kind: &str, blocked: bool) {
        use privacy_engine::PrivacyEngine as P;
        let (Some(host), false) = (P::host_of(url), self.net_paused) else { return };
        let page = P::host_of(page_url).unwrap_or_default();
        let related = |a: &str, b: &str| a == b || a.ends_with(&format!(".{b}")) || b.ends_with(&format!(".{a}"));
        let third_party = !page.is_empty() && !related(&host, &page);
        let t_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        if self.net_log.len() >= NET_LOG_CAP {
            self.net_log.pop_front();
        }
        self.net_log.push_back(NetEntry { t_ms, host, page, kind: kind.to_string(), blocked, third_party });
    }

    pub fn net_snapshot(&self) -> NetSnapshot {
        let mut by_type = std::collections::BTreeMap::new();
        let mut hosts: std::collections::HashMap<String, usize> = Default::default();
        let mut pages: std::collections::BTreeSet<(String, String)> = Default::default();
        for e in &self.net_log {
            *by_type.entry(e.kind.clone()).or_insert(0) += 1;
            *hosts.entry(e.host.clone()).or_insert(0) += 1;
            if e.third_party {
                pages.insert((e.page.clone(), e.host.clone()));
            }
        }
        let mut top_hosts: Vec<_> = hosts.into_iter().collect();
        top_hosts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        top_hosts.truncate(10);
        NetSnapshot {
            paused: self.net_paused,
            total: self.net_log.len(),
            blocked: self.net_log.iter().filter(|e| e.blocked).count(),
            third_party: self.net_log.iter().filter(|e| e.third_party).count(),
            by_type,
            top_hosts,
            recent: self.net_log.iter().rev().take(40).cloned().collect(),
            all_pages: pages.into_iter().collect(),
        }
    }

    pub fn set_filtering(&mut self, enabled: bool) -> Result<(), String> {
        self.persist(KEY_FILTERING, &enabled.to_string())?;
        self.privacy.filtering_enabled = enabled;
        Ok(())
    }

    fn load_prefs(&mut self) {
        self.prefs = prefs::DEFAULTS
            .iter()
            .filter(|(k, _)| *k != prefs::WALLPAPER_KEY)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.wallpaper = "aurora".to_string();
        if let Ok(saved) = self.storage.list_settings_with_prefix(prefs::PREFIX) {
            for (k, v) in saved {
                if prefs::validate(&k, &v).is_err() {
                    continue; // ignore corrupt or unknown stored values
                }
                if k == prefs::WALLPAPER_KEY {
                    self.wallpaper = v;
                } else {
                    self.prefs.insert(k, v);
                }
            }
        }
    }

    /// Validates, saves and applies a UI preference. Nothing changes if saving fails.
    pub fn set_pref(&mut self, key: &str, value: &str) -> Result<(), String> {
        prefs::validate(key, value)?;
        self.persist(key, value)?;
        if key == prefs::WALLPAPER_KEY {
            self.wallpaper = value.to_string();
        } else {
            self.prefs.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }

    pub fn pref_bool(&self, key: &str) -> bool {
        self.prefs.get(key).map(|v| v == "true").unwrap_or(false)
    }

    pub fn pref(&self, key: &str) -> Option<&str> {
        self.prefs.get(key).map(String::as_str)
    }

    /// Restores every setting to its default and removes the stored values.
    pub fn reset_settings(&mut self) -> Result<(), String> {
        self.storage
            .delete_settings(&[KEY_THEME, KEY_POWER, KEY_HTTPS_FIRST, KEY_FILTERING, "ui.fingerprint_mode"], prefs::PREFIX)
            .map_err(|e| format!("Could not reset settings: {e}"))?;
        self.theme = "midnight".to_string();
        self.power.apply_profile(PowerProfile::Balanced);
        self.network.https_first = NetworkConfig::default().https_first;
        self.privacy.filtering_enabled = true;
        self.load_prefs();
        Ok(())
    }

    pub fn diagnostics(&self) -> DiagnosticsReport {
        let suspended_tabs = self.tabs.tabs.iter().filter(|t| t.is_suspended).count();
        DiagnosticsReport {
            app_version: env!("CARGO_PKG_VERSION"),
            engine: WryBackend.info(),
            active_tabs: self.tabs.tabs.len(),
            suspended_tabs,
            privacy_stats: self.privacy.stats(),
            power_profile: format!("{:?}", self.power.profile),
            generated_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn security_events_snapshot(&self) -> Vec<SecurityEvent> {
        self.security_events.iter().rev().cloned().collect()
    }

    pub fn clear_security_events(&mut self) {
        self.security_events.clear();
    }

    /// Real local configuration audit derived strictly from active runtime state.
    pub fn hardening_audit(&self) -> Vec<HardeningFinding> {
        let mut out = Vec::new();
        out.push(HardeningFinding {
            id: "https_first",
            title: "HTTPS-first navigation",
            severity: if self.network.https_first { "ok" } else { "warn" },
            status: if self.network.https_first { "PROTECTED" } else { "ATTENTION" },
            detail: if self.network.https_first {
                "HTTP addresses and link navigations are upgraded to HTTPS where applicable.".into()
            } else {
                "HTTPS-first is disabled; plain HTTP navigations are allowed without upgrade.".into()
            },
            remediation: "Enable HTTPS-first in Settings > Privacy & Security.",
        });
        out.push(HardeningFinding {
            id: "shields_filtering",
            title: "AETHER Shields tracker & ad blocking",
            severity: if self.privacy.filtering_enabled { "ok" } else { "warn" },
            status: if self.privacy.filtering_enabled { "PROTECTED" } else { "ATTENTION" },
            detail: format!(
                "Filtering is {} ({} active allowlist exception(s)).",
                if self.privacy.filtering_enabled { "enabled" } else { "disabled" },
                self.privacy.exceptions.len()
            ),
            remediation: "Keep tracker blocking enabled and review per-site exceptions regularly.",
        });
        out.push(HardeningFinding {
            id: "ipc_origin",
            title: "IPC payload & origin validation",
            severity: "info",
            status: "PLATFORM_LIMITED",
            detail: "Typed IPC payload size limits and page-message validation are active. Wry does not expose full origin metadata in the IPC callback.".into(),
            remediation: "Review future Wry/WebView2 updates for origin-aware IPC callbacks.",
        });
        out.push(HardeningFinding {
            id: "vault_state",
            title: "AETHER Vault credential storage",
            severity: if self.vault.is_unlocked() { "info" } else { "ok" },
            status: if self.vault.is_unlocked() { "UNLOCKED" } else { "LOCKED" },
            detail: if self.vault.is_unlocked() {
                "Vault is currently unlocked in memory (AES-256-GCM + Argon2id).".into()
            } else {
                "Vault is locked in memory. DPAPI-backed on-disk persistence is not yet wired.".into()
            },
            remediation: "Lock the vault when idle.",
        });
        out.push(HardeningFinding {
            id: "event_retention",
            title: "Bounded in-memory logging",
            severity: "ok",
            status: "PROTECTED",
            detail: format!(
                "Security events capped at {} entries ({} current). Network observatory capped at {} entries ({} current), host names only.",
                SECURITY_EVENT_CAP, self.security_events.len(), NET_LOG_CAP, self.net_log.len()
            ),
            remediation: "No action required.",
        });
        out.push(HardeningFinding {
            id: "max_isolation",
            title: "AETHER MAX session isolation",
            severity: "info",
            status: if self.max_active { "ACTIVE_LOGICAL" } else { "INACTIVE" },
            detail: if self.max_active {
                "MAX flag is active and normal history writes are suppressed. Separate ephemeral WebView2 profile disposal is still pending.".into()
            } else {
                "Normal browsing session is active.".into()
            },
            remediation: "Do not treat MAX as equivalent to Tor or full OS-level isolation.",
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_persist_across_restart() {
        let dir = std::env::temp_dir().join(format!("aether-core-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("t.db");
        let db = db.to_str().unwrap();
        {
            let mut c = BrowserCore::new(db).unwrap();
            assert!(c.set_theme("oled").is_ok());
            assert!(c.set_theme("not-a-theme").is_err());
            c.set_power_profile(PowerProfile::Eco).unwrap();
            c.set_https_first(false).unwrap();
            c.set_filtering(false).unwrap();
            c.set_pref("ui.accent", "#22d3ee").unwrap();
            c.set_pref("ui.wallpaper", "data:image/png;base64,AAAA").unwrap();
            assert!(c.set_pref("ui.accent", "nope").is_err());
            assert_eq!(c.prefs["ui.accent"], "#22d3ee", "failed set must not change state");
        }
        let c = BrowserCore::new(db).unwrap();
        assert_eq!(c.theme, "oled");
        assert_eq!(c.power.profile, PowerProfile::Eco);
        assert!(!c.network.https_first);
        assert!(!c.privacy.filtering_enabled);
        assert_eq!(c.prefs["ui.accent"], "#22d3ee");
        assert!(c.wallpaper.starts_with("data:image/png"));
        assert_eq!(c.prefs["ui.density"], "comfortable", "defaults fill missing keys");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reset_restores_defaults_and_persists_it() {
        let dir = std::env::temp_dir().join(format!("aether-core-reset-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("t.db");
        let db = db.to_str().unwrap();
        {
            let mut c = BrowserCore::new(db).unwrap();
            c.set_theme("light").unwrap();
            c.set_pref("ui.density", "compact").unwrap();
            c.set_https_first(false).unwrap();
            c.reset_settings().unwrap();
            assert_eq!(c.theme, "midnight");
            assert_eq!(c.prefs["ui.density"], "comfortable");
            assert!(c.network.https_first);
        }
        let c = BrowserCore::new(db).unwrap();
        assert_eq!(c.theme, "midnight");
        assert_eq!(c.prefs["ui.density"], "comfortable");
        let _ = std::fs::remove_dir_all(dir);
    }
}
