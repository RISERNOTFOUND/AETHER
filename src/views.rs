//! One WebView per web tab: creation, event wiring and ownership.
//!
//! Each tab with web content owns an independent child `WebView` of the main
//! window, so it keeps its own navigation history, scroll position and page
//! state. Tabs on `aether://` pages own no WebView at all (the chrome renders
//! them), which keeps idle tabs cheap.

use crate::ipc::{DownloadEvent, PageEvent, PageMeta, PageMsg, UserEvent, FORWARDED_KEYS};
use browser_core::BrowserCore;
use network_manager::{is_blocked_navigation_scheme, upgrade_navigation};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

/// Runs in the main frame of every page. It can only report favicon and
/// back/forward availability; the Rust side validates whatever arrives.
const PAGE_SCRIPT: &str = r#"
(() => {
  if (window.top !== window) return;
  if (%FINGERPRINT_MODE%) {
    try {
      Object.defineProperties(navigator, {
        language: { get: () => 'en-US' }, languages: { get: () => ['en-US', 'en'] },
        platform: { get: () => 'Win32' }, hardwareConcurrency: { get: () => 8 },
        deviceMemory: { get: () => 8 }, maxTouchPoints: { get: () => 0 }
      });
      Object.defineProperty(screen, 'colorDepth', { get: () => 24 });
      Object.defineProperty(screen, 'pixelDepth', { get: () => 24 });
    } catch (_) {}
  }
  let last = '';
  const icon = () => {
    try {
      const l = document.querySelector('link[rel~="icon"], link[rel="shortcut icon"]');
      if (l && l.href) return new URL(l.href, location.href).href;
      return new URL('/favicon.ico', location.origin).href;
    } catch (_) { return null; }
  };
  const report = () => {
    try {
      const nav = window.navigation;
      const m = {
        t: 'meta',
        favicon: icon(),
        b: nav && typeof nav.canGoBack === 'boolean' ? nav.canGoBack : history.length > 1,
        f: nav && typeof nav.canGoForward === 'boolean' ? nav.canGoForward : false
      };
      const s = JSON.stringify(m);
      if (s === last) return;
      last = s;
      window.ipc.postMessage(s);
    } catch (_) {}
  };
  const KEYS = %KEYS%;
  window.addEventListener('keydown', (e) => {
    if (e.repeat || e.altKey) return;
    const k = (e.metaKey ? 'meta+' : e.ctrlKey ? 'ctrl+' : '') + (e.shiftKey ? 'shift+' : '') + e.key.toLowerCase();
    if (!KEYS.includes(k)) return;
    e.preventDefault();
    e.stopPropagation();
    try { window.ipc.postMessage(JSON.stringify({ t: 'key', k })); } catch (_) {}
  }, true);
  document.addEventListener('DOMContentLoaded', report);
  window.addEventListener('load', report);
  window.addEventListener('pageshow', report);
  window.addEventListener('popstate', report);
  if (window.navigation) {
    window.navigation.addEventListener('navigatesuccess', () => setTimeout(report, 0));
  }
})();
"#;

fn page_script(fingerprint_mode: bool) -> String {
    let keys = serde_json::to_string(FORWARDED_KEYS).unwrap_or_else(|_| "[]".into());
    PAGE_SCRIPT.replace("%KEYS%", &keys).replace("%FINGERPRINT_MODE%", if fingerprint_mode { "true" } else { "false" })
}

#[derive(Default)]
pub struct ContentViews {
    views: HashMap<String, WebView>,
}

impl ContentViews {
    pub fn contains(&self, tab_id: &str) -> bool {
        self.views.contains_key(tab_id)
    }

    pub fn get(&self, tab_id: &str) -> Option<&WebView> {
        self.views.get(tab_id)
    }

    pub fn insert(&mut self, tab_id: String, view: WebView) {
        self.views.insert(tab_id, view);
    }

    /// Dropping the `WebView` destroys the underlying WebView2 controller.
    pub fn remove(&mut self, tab_id: &str) -> bool {
        self.views.remove(tab_id).is_some()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &WebView)> {
        self.views.iter()
    }
}

pub struct ViewSpec<'a> {
    pub tab_id: &'a str,
    pub url: &'a str,
    pub private: bool,
    pub bounds: Rect,
    pub visible: bool,
}

pub struct ViewDeps<'a> {
    pub window: &'a Window,
    pub context: &'a mut WebContext,
    pub proxy: &'a EventLoopProxy<UserEvent>,
    pub core: &'a Rc<RefCell<BrowserCore>>,
}

pub fn build_content_view(deps: ViewDeps<'_>, spec: ViewSpec<'_>) -> wry::Result<WebView> {
    let ViewDeps {
        window,
        context,
        proxy,
        core,
    } = deps;
    let tab_id = spec.tab_id.to_string();
    let private = spec.private;

    let send = {
        let proxy = proxy.clone();
        let tab_id = tab_id.clone();
        move |event: PageEvent| {
            let _ = proxy.send_event(UserEvent::Page {
                tab_id: tab_id.clone(),
                event,
            });
        }
    };

    let nav_send = send.clone();
    let nav_core = Rc::clone(core);
    let navigation = move |url: String| -> bool {
        if is_blocked_navigation_scheme(&url) {
            nav_send(PageEvent::Blocked(url));
            return false;
        }
        // The core can be borrowed by the event loop while this handler runs
        // re-entrantly; in that rare case allow the navigation instead of panicking.
        if let Ok(c) = nav_core.try_borrow() {
            if url.starts_with("http://") || url.starts_with("https://") {
                if c.privacy.should_block(&url, &url, "document") {
                    nav_send(PageEvent::Blocked(url));
                    return false;
                }
                if let Some(https) = upgrade_navigation(&url, &c.network) {
                    nav_send(PageEvent::Upgrade(https));
                    return false;
                }
            }
        }
        true
    };

    let load_send = send.clone();
    let title_send = send.clone();
    let window_send = send.clone();
    let ipc_send = send;

    let dl_proxy = proxy.clone();
    let dl_done_proxy = proxy.clone();
    let dl_core = Rc::clone(core);

    let webview = WebViewBuilder::with_web_context(context)
        .with_url(spec.url)
        .with_bounds(spec.bounds)
        .with_visible(spec.visible)
        .with_incognito(private)
        .with_initialization_script_for_main_only(&page_script(core.borrow().pref_bool("ui.fingerprint_mode")), true)
        .with_navigation_handler(navigation)
        .with_on_page_load_handler(move |event, url| match event {
            PageLoadEvent::Started => load_send(PageEvent::LoadStarted(url)),
            PageLoadEvent::Finished => load_send(PageEvent::LoadFinished(url)),
        })
        .with_document_title_changed_handler(move |title| title_send(PageEvent::Title(title)))
        .with_new_window_req_handler(move |url| {
            window_send(PageEvent::NewWindow(url));
            false
        })
        .with_ipc_handler(move |req| {
            let body = req.body();
            if body.len() > 4096 {
                return;
            }
            match serde_json::from_str::<PageMsg>(body) {
                Ok(msg) if !msg.validate() => {}
                Ok(PageMsg::Meta { favicon, b, f }) => {
                    ipc_send(PageEvent::Meta(PageMeta { favicon, b, f }))
                }
                Ok(PageMsg::Key { k }) if FORWARDED_KEYS.contains(&k.as_str()) => {
                    ipc_send(PageEvent::Key(k))
                }
                _ => {}
            }
        })
        .with_download_started_handler(move |url, path| {
            if let Some(dir) = dl_core.borrow().pref("ui.download_dir").filter(|p| !p.is_empty()) {
                let folder = std::path::Path::new(dir);
                if folder.is_dir() {
                    let name = crate::downloads::file_name(path);
                    *path = folder.join(name);
                }
            }
            *path = crate::downloads::unique_path(path);
            let _ = dl_proxy.send_event(UserEvent::Download(DownloadEvent::Started {
                url,
                path: path.clone(),
                private,
            }));
            true
        })
        .with_download_completed_handler(move |url, path, success| {
            let _ = dl_done_proxy.send_event(UserEvent::Download(DownloadEvent::Finished {
                url,
                path,
                success,
                private,
            }));
        })
        .build_as_child(window)?;

    #[cfg(target_os = "windows")]
    attach_adblock_filter(&webview, Rc::clone(core));

    Ok(webview)
}

#[cfg(target_os = "windows")]
fn attach_adblock_filter(webview: &WebView, core: Rc<RefCell<BrowserCore>>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
    };
    use webview2_com::{take_pwstr, WebResourceRequestedEventHandler};
    use windows::core::{w, Interface, PWSTR};
    use wry::WebViewExtWindows;

    let Ok(core_wv) = (unsafe { webview.controller().CoreWebView2() }) else {
        return;
    };
    unsafe {
        let _ =
            core_wv.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);

        let wv_for_env = core_wv.clone();
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let Ok(req) = args.Request() else {
                return Ok(());
            };
            let mut uri_ptr = PWSTR::null();
            if req.Uri(&mut uri_ptr).is_err() {
                return Ok(());
            }
            let uri = take_pwstr(uri_ptr);
            if !uri.starts_with("http://") && !uri.starts_with("https://") {
                return Ok(());
            }

            let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
            let _ = args.ResourceContext(&mut ctx);
            let req_type = if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                "document"
            } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT {
                "script"
            } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE {
                "image"
            } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET {
                "stylesheet"
            } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST {
                "xhr"
            } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA {
                "media"
            } else {
                "other"
            };

            let mut source_url = uri.clone();
            let mut src_ptr = PWSTR::null();
            if wv_for_env.Source(&mut src_ptr).is_ok() {
                let s = take_pwstr(src_ptr);
                if !s.is_empty() {
                    source_url = s;
                }
            }

            let blocked = core
                .try_borrow()
                .map(|c| c.privacy.should_block(&uri, &source_url, req_type))
                .unwrap_or(false);

            if let Ok(mut c) = core.try_borrow_mut() {
                c.log_request(&uri, &source_url, req_type, blocked);
            }

            if blocked {
                if let Ok(wv2) = wv_for_env.cast::<ICoreWebView2_2>() {
                    if let Ok(env) = wv2.Environment() {
                        if let Ok(resp) = env.CreateWebResourceResponse(
                            None,
                            403,
                            w!("Blocked"),
                            w!("Content-Type: text/plain"),
                        ) {
                            let _ = args.SetResponse(&resp);
                        }
                    }
                }
            }
            Ok(())
        }));

        let mut token = 0i64;
        let _ = core_wv.add_WebResourceRequested(&handler, &mut token);
    }
}
