//! Application shell: window, chrome UI webview, sidebar webview, per-tab content webviews and
//! the event loop that routes everything between them.

use crate::downloads;
use crate::icon;
use crate::ipc::{DownloadEvent, IpcCommand, PageEvent, UserEvent};
use crate::paths;
use crate::views::{build_content_view, ContentViews, ViewDeps, ViewSpec};
use browser_core::BrowserCore;
use network_manager::resolve_address_input;
use power_manager::PowerProfile;
use serde::Serialize;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

const CSS: &str = include_str!("../ui/aether.css");
const COMMON_JS: &str = include_str!("../ui/common.js");
const CHROME_HTML: &str = include_str!("../ui/chrome.html");
const SIDEBAR_HTML: &str = include_str!("../ui/sidebar.html");
const PAGES_JS: &str = include_str!("../ui/pages.js");

/// Height of the chrome (tab strip + toolbar) while a web page is shown below it.
pub const TOP: f64 = 88.0;
/// Window edge (logical px) left free of WebViews for resize hit-testing.
const FRAME: f64 = 6.0;
const NEWTAB_URL: &str = "aether://newtab";
const SIDEBAR_ANIM_STEPS: u32 = 9;
const OBSIDIAN: (u8, u8, u8, u8) = (7, 11, 20, 255);

fn assemble(html: &str) -> String {
    html.replace("/*@CSS*/", CSS)
        .replace("//@COMMON", COMMON_JS)
        .replace("//@PAGES", PAGES_JS)
}

#[derive(Debug, Clone, Serialize)]
struct StartupStep {
    label: String,
    ms: u64,
}

#[derive(Debug, Serialize)]
struct TabsState {
    tabs: Vec<tab_manager::Tab>,
    active_tab_id: Option<String>,
    current_url: String,
    is_bookmarked: bool,
    zoom: f64,
    zoom_supported: bool,
    can_reopen: bool,
    live_views: usize,
}

#[derive(Debug, Serialize)]
struct UiState {
    #[serde(flatten)]
    tabs: TabsState,
    privacy: privacy_engine::PrivacyStats,
    privacy_rules: usize,
    power_profile: String,
    https_first: bool,
    theme: String,
    prefs: BTreeMap<String, String>,
    wallpaper_kind: String,
    bookmarks: Vec<storage::Bookmark>,
    pocket: Vec<storage::PocketItem>,
    history: Vec<storage::HistoryEntry>,
    downloads: Vec<storage::DownloadEntry>,
    top_sites: Vec<storage::HistoryEntry>,
    diagnostics: browser_core::DiagnosticsReport,
    startup: Vec<StartupStep>,
    maximized: bool,
    fullscreen: bool,
    sidebar_width: f64,
    data_dir: String,
    max_active: bool,
    max_started_at: Option<String>,
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
    }
}

// Field order matters: Rust drops fields top to bottom, and the WebViews must be
// destroyed before the window that owns them.
struct App {
    views: ContentViews,
    sidebar: Option<WebView>,
    chrome: WebView,
    context: WebContext,
    core: Rc<RefCell<BrowserCore>>,
    proxy: EventLoopProxy<UserEvent>,
    window: Window,
    // layout state
    overlay: bool,
    sidebar_open: bool,
    sidebar_w: f64,
    sidebar_cur: f64,
    sidebar_from: f64,
    sidebar_gen: u64,
    zoom: HashMap<String, f64>,
    // bookkeeping
    startup: Vec<StartupStep>,
    started: Instant,
    ui_ready_logged: bool,
    data_dir: String,
    exit: bool,
}

impl App {
    fn finish_max_cleanup(&mut self) -> bool {
        let private_ids: Vec<String> = self.core.borrow().tabs.tabs.iter().filter(|t| t.is_private).map(|t| t.id.clone()).collect();
        for id in private_ids { self.views.remove(&id); self.zoom.remove(&id); self.core.borrow_mut().tabs.close_tab(&id); }
        let _ = self.core.borrow().storage.clear_max_history();
        self.core.borrow_mut().exit_max();
        #[cfg(windows)]
        { return std::process::Command::new("ipconfig").arg("/flushdns").status().map(|s| s.success()).unwrap_or(false); }
        #[cfg(not(windows))]
        { false }
    }
    fn hibernate_inactive_tabs(&mut self) {
        if !self.core.borrow().pref_bool("ui.hibernate_inactive") { return; }
        let active = self.active_tab_id();
        let now = chrono::Utc::now().timestamp();
        let ids: Vec<String> = { let c = self.core.borrow(); c.tabs.tabs.iter().filter(|t| Some(&t.id) != active.as_ref() && !t.pinned && !t.is_private && !t.is_suspended && !t.url.starts_with("aether://") && now.saturating_sub(t.last_active_unix) >= 300).map(|t| t.id.clone()).collect() };
        for id in ids { if self.core.borrow_mut().tabs.hibernate(&id) { self.views.remove(&id); self.zoom.remove(&id); } }
        if self.core.borrow().tabs.tabs.iter().any(|t| t.is_suspended) { self.layout(); }
    }
    fn save_session_snapshot(&self) {
        let c = self.core.borrow();
        if !c.pref_bool("ui.restore_session") { return; }
        let urls: Vec<&str> = c.tabs.tabs.iter().filter(|t| !t.is_private && !t.url.starts_with("aether://")).map(|t| t.url.as_str()).take(32).collect();
        if let Ok(raw) = serde_json::to_string(&urls) { let _ = c.storage.set_setting("session.tabs", &raw); }
    }
    // ---------------------------------------------------------------- layout
    fn window_size(&self) -> LogicalSize<f64> {
        self.window
            .inner_size()
            .to_logical::<f64>(self.window.scale_factor())
    }

    fn frame(&self) -> f64 {
        if self.window.is_maximized() || self.window.fullscreen().is_some() {
            0.0
        } else {
            FRAME
        }
    }

    fn active_tab_id(&self) -> Option<String> {
        self.core.borrow().tabs.active_tab_id.clone()
    }

    fn content_rect(&self) -> Rect {
        let (s, f) = (self.window_size(), self.frame());
        rect(
            f + self.sidebar_cur,
            f + TOP,
            s.width - 2.0 * f - self.sidebar_cur,
            s.height - 2.0 * f - TOP,
        )
    }

    /// Positions chrome, sidebar and the active content WebView. Only the active tab's WebView
    /// is visible. While an overlay (menu, suggestions…) is open the chrome grows to the full
    /// window and covers the page, because native WebViews cannot be layered above each other.
    fn layout(&self) {
        let size = self.window_size();
        if size.width < 1.0 || size.height < 1.0 {
            return; // minimised
        }
        let f = self.frame();
        let (w, h) = (size.width - 2.0 * f, size.height - 2.0 * f);
        let active = self.active_tab_id();
        let has_view = active
            .as_deref()
            .map(|id| self.views.contains(id))
            .unwrap_or(false);
        let chrome_h = if has_view && !self.overlay { TOP } else { h };
        let _ = self.chrome.set_bounds(rect(f, f, w, chrome_h));
        if let Some(sb) = &self.sidebar {
            let show = self.sidebar_cur > 0.5 && !self.overlay;
            let _ = sb.set_visible(show);
            if show {
                let _ = sb.set_bounds(rect(f, f + TOP, self.sidebar_cur, h - TOP));
            }
        }
        for (id, view) in self.views.iter() {
            let show = Some(id.as_str()) == active.as_deref() && !self.overlay;
            let _ = view.set_visible(show);
            if show {
                let _ = view.set_bounds(self.content_rect());
            }
        }
    }

    fn focus_active(&self) {
        let active = self.active_tab_id();
        match active.as_deref().and_then(|id| self.views.get(id)) {
            Some(view) if !self.overlay => {
                let _ = view.focus();
            }
            _ => {
                let _ = self.chrome.focus();
            }
        }
    }

    fn motion_enabled(&self) -> bool {
        self.core
            .borrow()
            .prefs
            .get("ui.motion")
            .map(|m| m == "full")
            .unwrap_or(true)
    }

    fn set_sidebar_css(&self) {
        let js = format!(
            "document.documentElement.style.setProperty('--sbw','{}px');",
            self.sidebar_cur.round()
        );
        let _ = self.chrome.evaluate_script(&js);
    }

    fn animate_sidebar(&mut self, open: bool) {
        self.sidebar_open = open;
        let target = if open { self.sidebar_w } else { 0.0 };
        self.sidebar_gen += 1;
        self.sidebar_from = self.sidebar_cur;
        if open {
            self.ensure_sidebar();
        }
        if !self.motion_enabled() || (self.sidebar_cur - target).abs() < 0.5 {
            self.sidebar_cur = target;
            self.layout();
            self.set_sidebar_css();
            return;
        }
        let (gen, proxy) = (self.sidebar_gen, self.proxy.clone());
        // A short burst of timed frames, only while the animation runs (no idle timers).
        std::thread::spawn(move || {
            for step in 1..=SIDEBAR_ANIM_STEPS {
                std::thread::sleep(Duration::from_millis(14));
                if proxy
                    .send_event(UserEvent::SidebarFrame {
                        gen,
                        step,
                        steps: SIDEBAR_ANIM_STEPS,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
    }

    fn sidebar_frame(&mut self, gen: u64, step: u32, steps: u32) {
        if gen != self.sidebar_gen {
            return;
        }
        let target = if self.sidebar_open {
            self.sidebar_w
        } else {
            0.0
        };
        let t = step as f64 / steps as f64;
        let eased = 1.0 - (1.0 - t).powi(3);
        self.sidebar_cur = self.sidebar_from + (target - self.sidebar_from) * eased;
        self.layout();
        self.set_sidebar_css();
    }

    fn ensure_sidebar(&mut self) {
        if self.sidebar.is_some() {
            return;
        }
        let proxy = self.proxy.clone();
        let f = self.frame();
        let h = self.window_size().height - 2.0 * f;
        let built = WebViewBuilder::with_web_context(&mut self.context)
            .with_html(assemble(SIDEBAR_HTML))
            .with_bounds(rect(f, f + TOP, self.sidebar_w.max(1.0), h - TOP))
            .with_visible(false)
            .with_ipc_handler(move |req| {
                let _ = proxy.send_event(UserEvent::Chrome(req.body().to_string()));
            })
            .build_as_child(&self.window);
        match built {
            Ok(view) => self.sidebar = Some(view),
            Err(e) => {
                tracing::error!("Could not create the sidebar: {e}");
                self.notify("error", "Could not open the sidebar.");
            }
        }
    }

    // ---------------------------------------------------------------- state → UI
    fn tabs_state(&self) -> TabsState {
        let c = self.core.borrow();
        let active = c.tabs.active();
        let url = active
            .map(|t| t.url.clone())
            .unwrap_or_else(|| NEWTAB_URL.to_string());
        let id = active.map(|t| t.id.clone());
        TabsState {
            is_bookmarked: c.storage.is_bookmarked(&url),
            zoom: id
                .as_deref()
                .and_then(|i| self.zoom.get(i))
                .copied()
                .unwrap_or(1.0),
            zoom_supported: id
                .as_deref()
                .map(|i| self.views.contains(i))
                .unwrap_or(false),
            can_reopen: !c.tabs.recently_closed.is_empty(),
            live_views: self.views.iter().count(),
            tabs: c.tabs.tabs.clone(),
            active_tab_id: c.tabs.active_tab_id.clone(),
            current_url: url,
        }
    }

    fn eval_ui(&self, js: &str) {
        let _ = self.chrome.evaluate_script(js);
        if let Some(sb) = &self.sidebar {
            let _ = sb.evaluate_script(js);
        }
    }

    fn sync_tabs(&self) {
        if let Ok(json) = serde_json::to_string(&self.tabs_state()) {
            self.eval_ui(&format!(
                "window.__aetherTabs && window.__aetherTabs({json});"
            ));
        }
    }

    fn sync(&self) {
        let tabs = self.tabs_state();
        let state = {
            let c = self.core.borrow();
            let wallpaper_kind = if c.wallpaper.starts_with("data:") {
                "custom".to_string()
            } else {
                c.wallpaper.clone()
            };
            UiState {
                tabs,
                privacy: c.privacy.stats(),
                privacy_rules: privacy_engine::PrivacyEngine::built_in_rule_count(),
                power_profile: c.power.profile.name().to_string(),
                https_first: c.network.https_first,
                theme: c.theme.clone(),
                prefs: c.prefs.clone(),
                wallpaper_kind,
                bookmarks: c.storage.list_bookmarks().unwrap_or_default(),
                pocket: c.storage.pocket_list().unwrap_or_else(|e| {
                    tracing::error!("Reading list unavailable: {e}");
                    Vec::new()
                }),
                history: c.storage.list_history(200).unwrap_or_default(),
                downloads: c
                    .storage
                    .list_downloads()
                    .unwrap_or_default()
                    .into_iter()
                    .take(50)
                    .collect(),
                top_sites: c.storage.top_sites(12).unwrap_or_default(),
                diagnostics: c.diagnostics(),
                startup: self.startup.clone(),
                maximized: self.window.is_maximized(),
                fullscreen: self.window.fullscreen().is_some(),
                sidebar_width: self.sidebar_w,
                data_dir: self.data_dir.clone(),
                max_active: c.max_active,
                max_started_at: c.max_started_at.clone(),
            }
        };
        if let Ok(json) = serde_json::to_string(&state) {
            self.eval_ui(&format!(
                "window.__aetherSync && window.__aetherSync({json});"
            ));
        }
    }

    fn push_window_state(&self) {
        let js = format!(
            "window.__aetherWin && window.__aetherWin({{maximized:{},fullscreen:{}}});",
            self.window.is_maximized(),
            self.window.fullscreen().is_some()
        );
        let _ = self.chrome.evaluate_script(&js);
    }

    fn push_wallpaper(&self) {
        let w = self.core.borrow().wallpaper.clone();
        if let Ok(json) = serde_json::to_string(&w) {
            let _ = self.chrome.evaluate_script(&format!(
                "window.__aetherWallpaper && window.__aetherWallpaper({json});"
            ));
        }
    }

    /// One-shot message for the UI (toast). `kind` is one of: blocked, error, info.
    fn notify(&self, kind: &str, detail: &str) {
        let payload = serde_json::json!({ "kind": kind, "detail": detail });
        let _ = self.chrome.evaluate_script(&format!(
            "window.__aetherNotice && window.__aetherNotice({payload});"
        ));
    }

    fn report(&self, result: Result<(), String>) {
        if let Err(e) = result {
            tracing::warn!("{e}");
            self.notify("error", &e);
        }
    }

    // ---------------------------------------------------------------- tabs & navigation
    fn create_view(&mut self, tab_id: &str, url: &str, private: bool, visible: bool) -> bool {
        let spec = ViewSpec {
            tab_id,
            url,
            private,
            bounds: self.content_rect(),
            visible,
        };
        let deps = ViewDeps {
            window: &self.window,
            context: &mut self.context,
            proxy: &self.proxy,
            core: &self.core,
        };
        match build_content_view(deps, spec) {
            Ok(view) => {
                self.views.insert(tab_id.to_string(), view);
                true
            }
            Err(e) => {
                tracing::error!("Could not create web view for tab {tab_id}: {e}");
                self.notify(
                    "error",
                    "Could not open this page (web view creation failed).",
                );
                false
            }
        }
    }

    fn load_in_tab(&mut self, tab_id: &str, target: String) {
        if target.starts_with("aether://") {
            self.views.remove(tab_id);
            self.zoom.remove(tab_id);
            if let Some(tab) = self.core.borrow_mut().tabs.get_mut(tab_id) {
                tab.url = target.clone();
                tab.title = internal_title(&target).to_string();
                tab.is_loading = false;
                tab.favicon = None;
                tab.can_go_back = false;
                tab.can_go_forward = false;
            }
            self.layout();
            self.focus_active();
            return;
        }
        let blocked = self
            .core
            .borrow()
            .privacy
            .should_block(&target, &target, "document");
        if blocked {
            self.notify("blocked", &target);
            return;
        }
        let (private, is_active) = {
            let mut c = self.core.borrow_mut();
            let active = c.tabs.active_tab_id.as_deref() == Some(tab_id);
            let Some(tab) = c.tabs.get_mut(tab_id) else {
                return;
            };
            tab.url = target.clone();
            tab.title = target.clone();
            tab.is_loading = true;
            tab.favicon = None;
            (tab.is_private, active)
        };
        if let Some(view) = self.views.get(tab_id) {
            if let Err(e) = view.load_url(&target) {
                tracing::warn!("load_url failed: {e}");
                self.notify("error", "Could not start navigation.");
            }
        } else {
            self.create_view(tab_id, &target, private, is_active && !self.overlay);
        }
        self.layout();
        if is_active {
            self.focus_active();
        }
    }

    fn resolve(&self, input: &str) -> Result<String, String> {
        let c = self.core.borrow();
        let mut network = c.network.clone();
        if let Some((_, _, url)) = network_manager::SEARCH_PROVIDERS
            .iter()
            .find(|(key, _, _)| *key == c.pref("search.engine").unwrap_or("ddg"))
        {
            network.search_engine_url = (*url).to_string();
        }
        let target = resolve_address_input(input, &network)?;
        if input.trim().to_ascii_lowercase().starts_with("http://")
            && target.starts_with("https://")
        {
            c.privacy.record_https_upgrade();
        }
        Ok(target)
    }

    fn navigate_active(&mut self, input: &str) {
        let Some(tab_id) = self.active_tab_id() else {
            return;
        };
        match self.resolve(input) {
            Ok(target) => self.load_in_tab(&tab_id, target),
            Err(msg) => self.notify("error", &msg),
        }
    }

    fn open_tab(&mut self, url: &str, private: bool) {
        let title = if private { "Private Tab" } else { "New Tab" };
        let id = self
            .core
            .borrow_mut()
            .tabs
            .create_tab(NEWTAB_URL, title, private)
            .id;
        if url == NEWTAB_URL {
            self.layout();
            self.focus_active();
        } else {
            self.load_in_tab(&id, url.to_string());
        }
    }

    fn close_tab(&mut self, id: &str) {
        {
            let mut c = self.core.borrow_mut();
            c.tabs.close_tab(id);
            if c.tabs.tabs.is_empty() {
                c.tabs.create_tab(NEWTAB_URL, "New Tab", false);
            }
        }
        self.views.remove(id);
        self.zoom.remove(id);
        self.layout();
        self.focus_active();
    }

    fn eval_active(&self, js: &str) {
        let active = self.active_tab_id();
        if let Some(view) = active.as_deref().and_then(|id| self.views.get(id)) {
            let _ = view.evaluate_script(js);
        }
    }

    fn set_overlay(&mut self, open: bool) {
        if self.overlay != open {
            self.overlay = open;
            self.layout();
            if !open {
                // returning to the page: leave focus where the UI put it unless it was the menu
            }
        }
    }

    fn toggle_fullscreen(&self) {
        let next = if self.window.fullscreen().is_some() {
            None
        } else {
            Some(Fullscreen::Borderless(None))
        };
        self.window.set_fullscreen(next);
    }

    fn handle_key(&mut self, k: &str) {
        match k {
            "ctrl+t" | "meta+t" => self.open_tab(NEWTAB_URL, false),
            "ctrl+w" | "meta+w" => {
                if let Some(id) = self.active_tab_id() {
                    self.close_tab(&id);
                }
            }
            "ctrl+shift+t" | "meta+shift+t" => self.restore_tab(),
            "ctrl+l" | "meta+l" => {
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.__aetherFocusOmni && window.__aetherFocusOmni();");
            }
            "ctrl+d" | "meta+d" => self.toggle_bookmark(),
            "ctrl+shift+p" | "meta+shift+p" => {
                let _ = self.chrome.focus();
                let _ = self
                    .chrome
                    .evaluate_script("window.__aetherCommand && window.__aetherCommand();");
            }
            "ctrl+b" | "meta+b" => {
                let open = !self.sidebar_open;
                self.report(
                    self.core
                        .borrow_mut()
                        .set_pref("ui.sidebar_open", &open.to_string()),
                );
                self.animate_sidebar(open);
            }
            "f11" => self.toggle_fullscreen(),
            "ctrl+," | "meta+," => self.navigate_active("aether://settings"),
            _ => {}
        }
        self.sync();
    }

    fn restore_tab(&mut self) {
        let restored = self.core.borrow_mut().tabs.restore_last_closed();
        if let Some(tab) = restored {
            if tab.url.starts_with("aether://") {
                self.layout();
                self.focus_active();
            } else {
                self.load_in_tab(&tab.id, tab.url);
            }
        }
    }

    fn toggle_bookmark(&self) {
        let c = self.core.borrow();
        if let Some(tab) = c.tabs.active() {
            if tab.url.starts_with("aether://") {
                drop(c);
                self.notify("info", "Internal pages cannot be bookmarked.");
                return;
            }
            let result = if c.storage.is_bookmarked(&tab.url) {
                c.storage.remove_bookmark(&tab.url)
            } else {
                c.storage.add_bookmark(&tab.title, &tab.url)
            };
            if let Err(e) = result {
                drop(c);
                self.notify("error", &format!("Bookmark change failed: {e}"));
            }
        }
    }

    fn suggest(&self, query: &str, req: u64) {
        let q = query.trim();
        let mut out: Vec<serde_json::Value> = Vec::new();
        let c = self.core.borrow();
        if !q.is_empty() && c.pref_bool("ui.search_suggest") {
            let mut seen = std::collections::HashSet::new();
            for b in c.storage.search_bookmarks(q, 4).unwrap_or_default() {
                if seen.insert(b.url.clone()) {
                    out.push(serde_json::json!({"kind":"bookmark","title":b.title,"url":b.url}));
                }
            }
            for h in c.storage.search_history(q, 8).unwrap_or_default() {
                if seen.insert(h.url.clone()) {
                    out.push(serde_json::json!({"kind":"history","title":h.title,"url":h.url}));
                }
            }
        }
        drop(c);
        let _ = self.chrome.evaluate_script(&format!(
            "window.__aetherSuggestions && window.__aetherSuggestions({req}, {});",
            serde_json::Value::Array(out)
        ));
    }

    fn zoom_active(&mut self, mode: &str) {
        let Some(id) = self.active_tab_id() else {
            return;
        };
        let Some(view) = self.views.get(&id) else {
            self.notify("info", "Zoom applies to web pages.");
            return;
        };
        let cur = self.zoom.get(&id).copied().unwrap_or(1.0);
        let next = match mode {
            "in" => (cur + 0.1).min(3.0),
            "out" => (cur - 0.1).max(0.3),
            _ => 1.0,
        };
        let next = (next * 100.0).round() / 100.0;
        if view.zoom(next).is_ok() {
            self.zoom.insert(id, next);
        } else {
            self.notify("error", "Could not change zoom.");
        }
    }

    fn show_in_folder(&self, id: i64) {
        let entry = self.core.borrow().storage.get_download(id).ok().flatten();
        let Some(entry) = entry else {
            self.notify("error", "That download is no longer in the list.");
            return;
        };
        let path = std::path::PathBuf::from(&entry.save_path);
        if !path.exists() {
            self.notify("error", "The file no longer exists on disk.");
            return;
        }
        #[cfg(target_os = "windows")]
        {
            // explorer.exe reports exit code 1 even on success, so the status is ignored.
            let _ = std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open")
                .arg("-R")
                .arg(&path)
                .spawn();
        }
        #[cfg(target_os = "linux")]
        {
            if let Some(parent) = path.parent() {
                let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        self.notify("info", "Show in folder is not available on this platform.");
    }

    // ---------------------------------------------------------------- IPC
    fn handle_chrome(&mut self, raw: &str) {
        let cmd = match serde_json::from_str::<IpcCommand>(raw) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("Ignoring malformed chrome message: {e}");
                return;
            }
        };
        if let Err(e) = cmd.validate() {
            tracing::warn!("Rejected chrome IPC command: {e}");
            self.notify("error", "That browser command was rejected.");
            return;
        }
        match cmd {
            IpcCommand::Init => {
                if !self.ui_ready_logged {
                    self.ui_ready_logged = true;
                    self.startup.push(StartupStep {
                        label: "Interface loaded".into(),
                        ms: self.started.elapsed().as_millis() as u64,
                    });
                }
                self.push_wallpaper();
                self.push_window_state();
                self.set_sidebar_css();
            }
            IpcCommand::Navigate { url } => self.navigate_active(&url),
            IpcCommand::OpenUrl { url, new_tab } => match self.resolve(&url) {
                Ok(target) if new_tab.unwrap_or(false) => self.open_tab(&target, false),
                Ok(target) => {
                    if let Some(id) = self.active_tab_id() {
                        self.load_in_tab(&id, target);
                    }
                }
                Err(msg) => self.notify("error", &msg),
            },
            IpcCommand::Back => self.eval_active("window.history.back();"),
            IpcCommand::Forward => self.eval_active("window.history.forward();"),
            IpcCommand::Reload => {
                if let Some(v) = self
                    .active_tab_id()
                    .as_deref()
                    .and_then(|id| self.views.get(id))
                {
                    let _ = v.reload();
                }
            }
            IpcCommand::ReloadTab { id } => {
                if let Some(v) = self.views.get(&id) {
                    let _ = v.reload();
                }
            }
            IpcCommand::Stop => {
                self.eval_active("window.stop();");
                let mut c = self.core.borrow_mut();
                if let Some(id) = c.tabs.active_tab_id.clone() {
                    if let Some(tab) = c.tabs.get_mut(&id) {
                        tab.is_loading = false;
                    }
                }
            }
            IpcCommand::Suggest { query, req } => {
                self.suggest(&query, req);
                return;
            }
            IpcCommand::NewTab { private } => self.open_tab(NEWTAB_URL, private.unwrap_or(false)),
            IpcCommand::NetSnapshot => {
                let snap = self.core.borrow().net_snapshot();
                if let (Some(sb), Ok(json)) = (&self.sidebar, serde_json::to_string(&snap)) {
                    let _ = sb.evaluate_script(&format!("window.__aetherNet({json});"));
                }
                return;
            }
            IpcCommand::NetPause { paused } => {
                self.core.borrow_mut().net_paused = paused;
            }
            IpcCommand::NetClear => {
                self.core.borrow_mut().net_log.clear();
            }
            IpcCommand::ShieldRules { rules } => {
                let r = self.core.borrow_mut().set_shield_rules(&rules);
                self.report(r);
            }
            IpcCommand::ShieldException { host, allow } => {
                // Without a host, the exception applies to the active tab's site.
                let host = host.or_else(|| {
                    let c = self.core.borrow();
                    c.tabs
                        .active()
                        .and_then(|t| privacy_engine::PrivacyEngine::host_of(&t.url))
                });
                match host {
                    Some(h) => {
                        let r = self.core.borrow_mut().set_shield_exception(&h, allow);
                        self.report(r);
                    }
                    None => self.notify("info", "Shield exceptions apply to http(s) sites only."),
                }
            }
            IpcCommand::HibernateTabs { ids } => {
                for id in ids {
                    // The tab record stays; only the web view (and its memory) is released.
                    if self.core.borrow_mut().tabs.hibernate(&id) {
                        self.views.remove(&id);
                        self.zoom.remove(&id);
                    }
                }
                self.layout();
            }
            IpcCommand::SwitchTab { id } => {
                let needs_view = {
                    let c = self.core.borrow();
                    c.tabs.tabs.iter().any(|t| t.id == id && t.is_suspended)
                        && !self.views.contains(&id)
                };
                self.core.borrow_mut().tabs.set_active(&id);
                if needs_view {
                    let url = self
                        .core
                        .borrow()
                        .tabs
                        .active()
                        .map(|t| t.url.clone())
                        .unwrap_or_default();
                    if !self.create_view(&id, &url, false, true) {
                        // Keep it hibernated and keep the user on their previous tab's data intact.
                        if let Some(t) = self.core.borrow_mut().tabs.get_mut(&id) {
                            t.is_suspended = true;
                        }
                        self.notify(
                            "error",
                            "This hibernated tab could not be restored. Its address is kept.",
                        );
                    }
                }
                self.layout();
                self.focus_active();
            }
            IpcCommand::CloseTab { id } => self.close_tab(&id),
            IpcCommand::CloseOthers { id } => {
                let closed = self.core.borrow_mut().tabs.close_others(&id);
                for c in closed {
                    self.views.remove(&c);
                    self.zoom.remove(&c);
                }
                self.layout();
                self.focus_active();
            }
            IpcCommand::DuplicateTab { id } => {
                let copy = self.core.borrow_mut().tabs.duplicate(&id);
                if let Some(tab) = copy {
                    if tab.url.starts_with("aether://") {
                        self.layout();
                    } else {
                        self.load_in_tab(&tab.id, tab.url);
                    }
                }
            }
            IpcCommand::PinTab { id, pinned } => {
                self.core.borrow_mut().tabs.set_pinned(&id, pinned);
            }
            IpcCommand::MoveTab { id, to } => {
                self.core.borrow_mut().tabs.move_tab(&id, to);
            }
            IpcCommand::RestoreTab => self.restore_tab(),
            IpcCommand::WindowMinimize => self.window.set_minimized(true),
            IpcCommand::WindowToggleMaximize => {
                self.window.set_maximized(!self.window.is_maximized());
            }
            IpcCommand::WindowClose | IpcCommand::Exit => self.exit = true,
            IpcCommand::WindowDrag => {
                let _ = self.window.drag_window();
                return;
            }
            IpcCommand::ToggleFullscreen => self.toggle_fullscreen(),
            IpcCommand::ToggleSidebar => {
                let open = !self.sidebar_open;
                self.report(
                    self.core
                        .borrow_mut()
                        .set_pref("ui.sidebar_open", &open.to_string()),
                );
                self.animate_sidebar(open);
            }
            IpcCommand::OpenSidebar { section } => {
                let r = self
                    .core
                    .borrow_mut()
                    .set_pref("ui.sidebar_section", &section);
                self.report(r);
                if !self.sidebar_open {
                    self.report(self.core.borrow_mut().set_pref("ui.sidebar_open", "true"));
                    self.animate_sidebar(true);
                }
            }
            IpcCommand::SetSidebarWidth { width } => {
                self.sidebar_w = (width as f64).clamp(220.0, 520.0);
                if self.sidebar_open {
                    self.sidebar_cur = self.sidebar_w;
                    self.layout();
                    self.set_sidebar_css();
                }
                return; // live drag: persisted by a final `set_pref ui.sidebar_width`
            }
            IpcCommand::ChooseDownloadFolder => {
                let mut dialog = rfd::FileDialog::new().set_title("Choose AETHER download folder");
                if let Some(current) = self.core.borrow().pref("ui.download_dir").filter(|p| !p.is_empty()) {
                    dialog = dialog.set_directory(current);
                }
                if let Some(path) = dialog.pick_folder() {
                    self.report(self.core.borrow_mut().set_pref("ui.download_dir", &path.to_string_lossy()));
                }
            }
            IpcCommand::Overlay { open } => {
                self.set_overlay(open);
                return;
            }
            IpcCommand::Zoom { mode } => self.zoom_active(&mode),
            IpcCommand::Print => {
                let active = self.active_tab_id();
                match active.as_deref().and_then(|id| self.views.get(id)) {
                    Some(v) => {
                        if v.print().is_err() {
                            self.notify("error", "Could not open the print dialog.");
                        }
                    }
                    None => self.notify("info", "Printing applies to web pages."),
                }
            }
            IpcCommand::GeneratePassword {
                length,
                upper,
                lower,
                digits,
                symbols,
                no_ambiguous,
            } => {
                // Reply to the sidebar only; the value is never logged or persisted.
                match generator::generate(length, [upper, lower, digits, symbols], no_ambiguous) {
                    Ok(p) => {
                        if let (Some(sb), Ok(json)) = (&self.sidebar, serde_json::to_string(&p)) {
                            let _ =
                                sb.evaluate_script(&format!("window.__aetherPassword({json});"));
                        }
                    }
                    Err(e) => self.notify("error", &e),
                }
                return;
            }
            IpcCommand::AnalyzePassword { password } => {
                let analysis = security_suite::analyze_password(&password);
                if let Ok(json) = serde_json::to_string(&analysis) {
                    self.eval_ui(&format!("window.__aetherPasswordAnalysis && window.__aetherPasswordAnalysis({json});"));
                }
            }
            IpcCommand::PocketSave => {
                let tab = self
                    .core
                    .borrow()
                    .tabs
                    .active()
                    .map(|t| (t.title.clone(), t.url.clone(), t.is_private));
                match tab {
                    Some((_, _, true)) => {
                        self.notify("info", "Private pages are not saved to Pocket.")
                    }
                    Some((title, url, false)) if !url.starts_with("aether://") => {
                        let r = self
                            .core
                            .borrow()
                            .storage
                            .pocket_save(&title, &url)
                            .map_err(|e| e.to_string());
                        self.report(r);
                    }
                    _ => self.notify("info", "This page cannot be saved."),
                }
            }
            IpcCommand::PocketUpdate {
                url,
                note,
                folder,
                is_read,
            } => {
                let r = self
                    .core
                    .borrow()
                    .storage
                    .pocket_update(&url, &note, &folder, is_read)
                    .map_err(|e| e.to_string());
                self.report(r);
            }
            IpcCommand::PocketRemove { url } => {
                let r = self
                    .core
                    .borrow()
                    .storage
                    .pocket_remove(&url)
                    .map_err(|e| e.to_string());
                self.report(r);
            }
            IpcCommand::ToggleBookmark => self.toggle_bookmark(),
            IpcCommand::RemoveBookmark { url } => {
                let r = self
                    .core
                    .borrow()
                    .storage
                    .remove_bookmark(&url)
                    .map_err(|e| e.to_string());
                self.report(r);
            }
            IpcCommand::ClearHistory => {
                let r = self
                    .core
                    .borrow()
                    .storage
                    .clear_history()
                    .map_err(|e| e.to_string());
                self.report(r);
            }
            IpcCommand::ClearDownloads => {
                let r = self
                    .core
                    .borrow()
                    .storage
                    .clear_downloads()
                    .map_err(|e| e.to_string());
                self.report(r);
            }
            IpcCommand::ShowInFolder { id } => self.show_in_folder(id),
            IpcCommand::SetPowerProfile { profile } => match PowerProfile::from_name(&profile) {
                Some(p) => {
                    let r = self.core.borrow_mut().set_power_profile(p);
                    self.report(r);
                }
                None => self.notify("error", "Unknown power profile."),
            },
            IpcCommand::ToggleHttpsFirst { enabled } => {
                let r = self.core.borrow_mut().set_https_first(enabled);
                self.report(r);
            }
            IpcCommand::ToggleFiltering { enabled } => {
                let r = self.core.borrow_mut().set_filtering(enabled);
                self.report(r);
            }
            IpcCommand::SetTheme { theme } => {
                let r = self.core.borrow_mut().set_theme(&theme);
                self.report(r);
            }
            IpcCommand::SetPref { key, value } => {
                let r = self.core.borrow_mut().set_pref(&key, &value);
                let ok = r.is_ok();
                self.report(r);
                if ok {
                    if key == "ui.sidebar_width" {
                        self.sidebar_w = value.parse().unwrap_or(self.sidebar_w);
                    }
                    if key == "ui.wallpaper" {
                        self.push_wallpaper();
                    }
                    if key == "ui.notes" {
                        // typed in the sidebar; no full re-sync needed for every keystroke batch
                        self.sync_tabs();
                        return;
                    }
                }
            }
            IpcCommand::ResetSettings => {
                let r = self.core.borrow_mut().reset_settings();
                let ok = r.is_ok();
                self.report(r);
                if ok {
                    self.sidebar_w = 300.0;
                    self.animate_sidebar(false);
                    self.push_wallpaper();
                    self.notify("info", "Settings were reset to their defaults.");
                }
            }
            IpcCommand::EnterMax => {
                match std::env::current_exe() {
                    Ok(exe) => {
                        let max_dir = paths::data_dir().join("MAX");
                        let _ = std::fs::create_dir_all(&max_dir);
                        match std::process::Command::new(exe).env("AETHER_MAX_WINDOW", "1").env("AETHER_DATA_DIR", &max_dir).spawn() {
                            Ok(_) => self.notify("ok", "AETHER MAX opened in a separate desktop window."),
                            Err(_) => self.notify("error", "Could not open the AETHER MAX window."),
                        }
                    }
                    Err(_) => self.notify("error", "Could not locate the AETHER executable."),
                }
            }
            IpcCommand::ExitMax => {
                let dns_ok = self.finish_max_cleanup();
                self.notify("info", if dns_ok { "AETHER MAX ended. Private tabs closed and DNS cache flushed." } else { "AETHER MAX ended. Private tabs closed, but DNS flush failed." });
                self.sync_tabs();
            }
            IpcCommand::RefreshNetworkLease => {
                #[cfg(windows)]
                {
                    let release = std::process::Command::new("ipconfig").arg("/release").output();
                    let renew = std::process::Command::new("ipconfig").arg("/renew").output();
                    match (release, renew) {
                        (Ok(a), Ok(b)) if a.status.success() && b.status.success() => self.notify("ok", "Network lease refreshed: IP released and renewed."),
                        (Ok(a), Ok(b)) => self.notify("error", &format!("Network refresh failed (release {}, renew {}).", a.status, b.status)),
                        _ => self.notify("error", "Could not run ipconfig. Check Windows permissions."),
                    }
                }
                #[cfg(not(windows))]
                self.notify("error", "Network lease refresh is only available on Windows.");
            }
            IpcCommand::OpenFeatureControl => {
                if let Ok(exe) = std::env::current_exe() {
                    if std::process::Command::new(exe).env("AETHER_CONTROL_WINDOW", "1").current_dir(std::env::current_dir().unwrap_or_default()).spawn().is_err() { self.notify("error", "Could not open Feature Control Center."); }
                }
            }
            IpcCommand::UnlockVault { master_password } => {
                let r = self.core.borrow_mut().unlock_vault(&master_password);
                self.report(r.map(|_| ())); // password is never logged or persisted
            }
            IpcCommand::LockVault => {
                self.core.borrow_mut().lock_vault();
                self.notify("info", "AETHER Vault locked.");
            }
            IpcCommand::VaultList => {
                match self.core.borrow().list_vault_entries() {
                    Ok(entries) => {
                        let json =
                            serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string());
                        let _ = self.chrome.evaluate_script(&format!(
                            "window.__aetherVaultList && window.__aetherVaultList({json});"
                        ));
                    }
                    Err(e) => self.notify("error", &e),
                }
                return;
            }
            IpcCommand::VaultDelete { id } => {
                let r = self.core.borrow_mut().delete_vault_entry(&id);
                self.report(r.map(|_| ()));
            }
            IpcCommand::VaultAudit => {
                match self.core.borrow().vault_reused_passwords() {
                    Ok(groups) => {
                        let json =
                            serde_json::to_string(&groups).unwrap_or_else(|_| "[]".to_string());
                        let _ = self.chrome.evaluate_script(&format!(
                            "window.__aetherVaultAudit && window.__aetherVaultAudit({json});"
                        ));
                    }
                    Err(e) => self.notify("error", &e),
                }
                return;
            }
            IpcCommand::SecurityAudit => {
                let findings = self.core.borrow().hardening_audit();
                let json = serde_json::to_string(&findings).unwrap_or_else(|_| "[]".to_string());
                let _ = self.chrome.evaluate_script(&format!(
                    "window.__aetherSecurityAudit && window.__aetherSecurityAudit({json});"
                ));
                return;
            }
            IpcCommand::SecurityEvents => {
                let events = self.core.borrow().security_events_snapshot();
                let json = serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string());
                let _ = self.chrome.evaluate_script(&format!(
                    "window.__aetherSecurityEvents && window.__aetherSecurityEvents({json});"
                ));
                return;
            }
            IpcCommand::ClearSecurityEvents => {
                self.core.borrow_mut().clear_security_events();
                self.notify("ok", "Security event log cleared.");
            }
        }
        self.sync();
    }

    fn handle_page(&mut self, tab_id: &str, event: PageEvent) {
        // Late events from a tab that has since been closed are ignored.
        if self.core.borrow().tabs.get(tab_id).is_none() {
            return;
        }
        let mut full = false;
        match event {
            PageEvent::LoadStarted(url) => {
                if let Some(tab) = self.core.borrow_mut().tabs.get_mut(tab_id) {
                    tab.is_loading = true;
                    tab.url = url;
                }
            }
            PageEvent::LoadFinished(url) => {
                let mut c = self.core.borrow_mut();
                let mut record = None;
                if let Some(tab) = c.tabs.get_mut(tab_id) {
                    tab.is_loading = false;
                    tab.url = url.clone();
                    if !tab.is_private {
                        record = Some(tab.title.clone());
                    }
                }
                if let Some(title) = record {
                    let is_web = url.starts_with("http://") || url.starts_with("https://");
                    let same_as_last = c.storage.last_history_url().ok().flatten().as_deref()
                        == Some(url.as_str());
                    if is_web && !same_as_last {
                        let _ = c.storage.add_history_scoped(&title, &url, c.max_active);
                        full = true;
                    }
                }
            }
            PageEvent::Title(title) => {
                let mut c = self.core.borrow_mut();
                let mut update = None;
                if let Some(tab) = c.tabs.get_mut(tab_id) {
                    let t = title.trim();
                    if !t.is_empty() {
                        tab.title = t.chars().take(300).collect();
                    }
                    if !tab.is_private {
                        update = Some((tab.url.clone(), tab.title.clone()));
                    }
                }
                if let Some((url, title)) = update {
                    let _ = c.storage.update_history_title(&url, &title);
                }
            }
            PageEvent::Meta(meta) => {
                if let Some(tab) = self.core.borrow_mut().tabs.get_mut(tab_id) {
                    tab.can_go_back = meta.b;
                    tab.can_go_forward = meta.f;
                    tab.favicon = if tab.is_private {
                        None // avoid network requests from the chrome for private tabs
                    } else {
                        meta.favicon.filter(|f| {
                            f.len() <= 2048
                                && (f.starts_with("https://") || f.starts_with("http://"))
                        })
                    };
                }
            }
            PageEvent::Key(k) => {
                // Only the active tab's page may drive browser shortcuts.
                if self.active_tab_id().as_deref() == Some(tab_id) {
                    self.handle_key(&k);
                }
                return;
            }
            PageEvent::NewWindow(url) => {
                let private = self
                    .core
                    .borrow()
                    .tabs
                    .get(tab_id)
                    .map(|t| t.is_private)
                    .unwrap_or(false);
                if url.starts_with("http://") || url.starts_with("https://") {
                    self.open_tab(&url, private);
                }
            }
            PageEvent::Upgrade(https_url) => {
                self.core.borrow().privacy.record_https_upgrade();
                if let Some(view) = self.views.get(tab_id) {
                    let _ = view.load_url(&https_url);
                }
                full = true;
            }
            PageEvent::Blocked(url) => {
                self.notify("blocked", &url);
                full = true;
            }
        }
        if full {
            self.sync();
        } else {
            self.sync_tabs();
        }
    }

    fn handle_download(&mut self, event: DownloadEvent) {
        {
            let c = self.core.borrow();
            match event {
                DownloadEvent::Started { url, path, private } => {
                    if !private {
                        let _ = c.storage.add_download(
                            &downloads::file_name(&path),
                            &url,
                            &path.to_string_lossy(),
                            "in_progress",
                        );
                    }
                }
                DownloadEvent::Finished {
                    url,
                    path,
                    success,
                    private,
                } => {
                    if !private {
                        let p = path.as_ref().map(|p| p.to_string_lossy().into_owned());
                        let _ = c.storage.finish_download(&url, p.as_deref(), success);
                    }
                }
            }
        }
        self.sync();
    }
}

fn internal_title(url: &str) -> &'static str {
    match url {
        "aether://newtab" => "New Tab",
        "aether://settings" => "Settings",
        "aether://bookmarks" => "Bookmarks",
        "aether://history" => "History",
        "aether://downloads" => "Downloads",
        "aether://security" => "Aether Generate",
        "aether://about" => "About AETHER",
        _ => "AETHER",
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let mut startup: Vec<StartupStep> = Vec::new();
    let step = |label: &str, startup: &mut Vec<StartupStep>| {
        startup.push(StartupStep {
            label: label.to_string(),
            ms: started.elapsed().as_millis() as u64,
        });
    };

    let data_dir = paths::data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let db_path = data_dir.join("aether_data.db");
    if let Ok(cwd) = std::env::current_dir() {
        match paths::migrate_legacy_db(&cwd.join("aether_data.db"), &db_path) {
            Ok(true) => tracing::info!("Copied prototype database into {}", data_dir.display()),
            Ok(false) => {}
            Err(e) => tracing::warn!("Could not migrate prototype database: {e}"),
        }
    }
    tracing::info!("Data directory: {}", data_dir.display());
    step("Data folder ready", &mut startup);

    let core = Rc::new(RefCell::new(BrowserCore::new(
        db_path.to_str().ok_or("data path is not valid UTF-8")?,
    )?));
    let max_window = std::env::var_os("AETHER_MAX_WINDOW").is_some();
    if max_window { core.borrow_mut().enter_max(); }
    if std::env::var_os("AETHER_CONTROL_WINDOW").is_some() {
        let active_id = { core.borrow().tabs.active_tab_id.clone() };
        if let Some(id) = active_id {
            if let Some(tab) = core.borrow_mut().tabs.get_mut(&id) { tab.url = "aether://settings".into(); tab.title = "Feature Control Center".into(); }
        }
    }
    step("Database opened, settings loaded", &mut startup);
    core.borrow_mut().privacy.load_bundled_lists();
    step("Filter lists loaded", &mut startup);
    let rules = privacy_engine::PrivacyEngine::built_in_rule_count();
    step(
        &format!("Privacy engine ready ({rules} built-in rules)"),
        &mut startup,
    );

    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let icon = Icon::from_rgba(icon::app_icon_rgba(64), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title(if max_window { "AETHER MAX" } else if std::env::var_os("AETHER_CONTROL_WINDOW").is_some() { "AETHER Feature Control" } else { "AETHER" })
        .with_decorations(false)
        .with_window_icon(icon)
        .with_background_color(OBSIDIAN)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(720.0, 480.0))
        .build(&event_loop)?;
    step("Window created", &mut startup);

    let (sidebar_open, sidebar_w) = {
        let c = core.borrow();
        (
            c.pref_bool("ui.sidebar_open"),
            c.prefs
                .get("ui.sidebar_width")
                .and_then(|w| w.parse::<f64>().ok())
                .unwrap_or(300.0),
        )
    };

    let mut context = WebContext::new(Some(data_dir.join("WebView")));
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let ipc_proxy = proxy.clone();
    let chrome = WebViewBuilder::with_web_context(&mut context)
        .with_html(assemble(CHROME_HTML))
        .with_bounds(rect(
            FRAME,
            FRAME,
            size.width - 2.0 * FRAME,
            size.height - 2.0 * FRAME,
        ))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Chrome(req.body().to_string()));
        })
        .build_as_child(&window)?;
    step("Interface engine started", &mut startup);

    let mut app = App {
        views: ContentViews::default(),
        sidebar: None,
        chrome,
        context,
        core,
        proxy,
        window,
        overlay: false,
        sidebar_open,
        sidebar_w,
        sidebar_cur: if sidebar_open { sidebar_w } else { 0.0 },
        sidebar_from: 0.0,
        sidebar_gen: 0,
        zoom: HashMap::new(),
        startup,
        started,
        ui_ready_logged: false,
        data_dir: data_dir.display().to_string(),
        exit: false,
    };
    if sidebar_open {
        app.ensure_sidebar();
        app.layout();
    }

    // `run_return` (instead of `run`) hands control back after the loop exits, so the App is
    // dropped normally: content WebViews, sidebar, chrome, then the window.
    let code = event_loop.run_return(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(std::time::Instant::now() + std::time::Duration::from_secs(10));
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => app.exit = true,
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                app.layout();
                app.push_window_state();
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => app.focus_active(),
            Event::UserEvent(UserEvent::Chrome(raw)) => app.handle_chrome(&raw),
            Event::UserEvent(UserEvent::Page { tab_id, event }) => app.handle_page(&tab_id, event),
            Event::UserEvent(UserEvent::Download(ev)) => app.handle_download(ev),
            Event::UserEvent(UserEvent::SidebarFrame { gen, step, steps }) => {
                app.sidebar_frame(gen, step, steps)
            }
            _ => {}
        }
        if app.exit {
            app.save_session_snapshot();
            *control_flow = ControlFlow::Exit;
        } else {
            app.hibernate_inactive_tabs();
        }
    });
    tracing::info!("Event loop exited with code {code}; shutdown complete");
    if max_window {
        let ask = rfd::MessageDialog::new()
            .set_title("AETHER MAX — refresh network lease?")
            .set_description("Run ipconfig /release and ipconfig /renew? Your connection may briefly drop and every app will be affected.")
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if ask == rfd::MessageDialogResult::Yes {
            let _ = std::process::Command::new("ipconfig").arg("/release").status();
            let _ = std::process::Command::new("ipconfig").arg("/renew").status();
        }
        if data_dir.file_name().and_then(|n| n.to_str()) == Some("MAX") {
            if let Err(e) = std::fs::remove_dir_all(&data_dir) {
                tracing::warn!("Could not delete AETHER MAX data directory {}: {e}", data_dir.display());
            } else {
                tracing::info!("Deleted AETHER MAX data directory {}", data_dir.display());
            }
        }
    }
    Ok(())
}
