//! Message types shared between the Rust core, the chrome UI and page webviews.

use serde::Deserialize;
use std::path::PathBuf;

/// Commands sent by the trusted browser-chrome UI and the sidebar (`ui/*.html`).
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum IpcCommand {
    Init,
    // navigation
    Navigate {
        url: String,
    },
    OpenUrl {
        url: String,
        new_tab: Option<bool>,
    },
    Back,
    Forward,
    Reload,
    Stop,
    Suggest {
        query: String,
        req: u64,
    },
    // tabs
    NewTab {
        private: Option<bool>,
    },
    SwitchTab {
        id: String,
    },
    CloseTab {
        id: String,
    },
    CloseOthers {
        id: String,
    },
    DuplicateTab {
        id: String,
    },
    PinTab {
        id: String,
        pinned: bool,
    },
    MoveTab {
        id: String,
        to: usize,
    },
    ReloadTab {
        id: String,
    },
    RestoreTab,
    // window
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowDrag,
    ToggleFullscreen,
    Exit,
    // sidebar / overlay layout
    ToggleSidebar,
    OpenSidebar {
        section: String,
    },
    SetSidebarWidth {
        width: u32,
    },
    ChooseDownloadFolder,
    Overlay {
        open: bool,
    },
    // page actions
    Zoom {
        mode: String,
    },
    Print,
    GeneratePassword {
        length: usize,
        upper: bool,
        lower: bool,
        digits: bool,
        symbols: bool,
        no_ambiguous: bool,
    },
    AnalyzePassword {
        password: String,
    },
    // data
    NetSnapshot,
    NetPause {
        paused: bool,
    },
    NetClear,
    ShieldRules {
        rules: String,
    },
    ShieldException {
        host: Option<String>,
        allow: bool,
    },
    HibernateTabs {
        ids: Vec<String>,
    },
    PocketSave,
    PocketUpdate {
        url: String,
        note: String,
        folder: String,
        is_read: bool,
    },
    PocketRemove {
        url: String,
    },
    ToggleBookmark,
    RemoveBookmark {
        url: String,
    },
    ClearHistory,
    ClearDownloads,
    ShowInFolder {
        id: i64,
    },
    // settings
    SetPowerProfile {
        profile: String,
    },
    ToggleHttpsFirst {
        enabled: bool,
    },
    ToggleFiltering {
        enabled: bool,
    },
    SetTheme {
        theme: String,
    },
    SetPref {
        key: String,
        value: String,
    },
    ResetSettings,
    EnterMax,
    ExitMax,
    RefreshNetworkLease,
    OpenFeatureControl,
    UnlockVault {
        master_password: String,
    },
    LockVault,
    VaultList,
    VaultDelete {
        id: String,
    },
    VaultAudit,
    SecurityAudit,
    SecurityEvents,
    ClearSecurityEvents,
}

impl IpcCommand {
    pub fn validate(&self) -> Result<(), &'static str> {
        let text_limit = |v: &str, max: usize| {
            if v.len() <= max {
                Ok(())
            } else {
                Err("IPC text payload exceeds the limit")
            }
        };
        match self {
            Self::Navigate { url } | Self::OpenUrl { url, .. } => text_limit(url, 16 * 1024),
            Self::Suggest { query, .. } => text_limit(query, 512),
            Self::ShieldRules { rules } => text_limit(rules, 4_000_000),
            Self::ShieldException { host, .. } => {
                host.as_deref().map_or(Ok(()), |h| text_limit(h, 255))
            }
            Self::SetPref { key, value } => {
                text_limit(key, 128)?;
                text_limit(value, 1_500_000)
            }
            Self::UnlockVault { master_password } => text_limit(master_password, 1024),
            _ => Ok(()),
        }
    }
}

impl PageMsg {
    pub fn validate(&self) -> bool {
        match self {
            Self::Meta { favicon, .. } => favicon.as_deref().map_or(true, |url| {
                url.len() <= 4096 && (url.starts_with("https://") || url.starts_with("http://"))
            }),
            Self::Key { k } => FORWARDED_KEYS.contains(&k.as_str()),
        }
    }
}

/// Messages posted by the injected script inside a web page. Pages are untrusted, so every
/// field is validated before use and the tab identity always comes from Rust.
#[derive(Debug, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum PageMsg {
    Meta {
        favicon: Option<String>,
        b: bool,
        f: bool,
    },
    Key {
        k: String,
    },
}

#[derive(Debug)]
pub struct PageMeta {
    pub favicon: Option<String>,
    pub b: bool,
    pub f: bool,
}

/// Shortcuts a page may forward to the browser (only these are acted on).
pub const FORWARDED_KEYS: &[&str] = &[
    "ctrl+t",
    "ctrl+w",
    "ctrl+shift+t",
    "ctrl+l",
    "ctrl+d",
    "ctrl+shift+p",
    "ctrl+b",
    "f11",
    "ctrl+,",
];

#[derive(Debug)]
pub enum PageEvent {
    LoadStarted(String),
    LoadFinished(String),
    Title(String),
    Meta(PageMeta),
    Key(String),
    /// A page asked for a new window (`target=_blank`, `window.open`).
    NewWindow(String),
    /// A link navigation to http:// that HTTPS-first wants to replace.
    Upgrade(String),
    Blocked(String),
}

#[derive(Debug)]
pub enum DownloadEvent {
    Started {
        url: String,
        path: PathBuf,
        private: bool,
    },
    Finished {
        url: String,
        path: Option<PathBuf>,
        success: bool,
        private: bool,
    },
}

#[derive(Debug)]
pub enum UserEvent {
    Chrome(String),
    Page {
        tab_id: String,
        event: PageEvent,
    },
    Download(DownloadEvent),
    /// One frame of the sidebar open/close animation (stale generations are ignored).
    SidebarFrame {
        gen: u64,
        step: u32,
        steps: u32,
    },
}
