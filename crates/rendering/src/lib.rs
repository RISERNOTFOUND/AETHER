use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineInfo {
    pub name: &'static str,
    pub backend: &'static str,
    pub servo_migration_ready: bool,
}

/// Trait abstracting the web content rendering backend.
/// Currently implemented by `WryBackend` (WebView2 on Windows),
/// with a clean migration path to `ServoBackend` (`libservo`).
pub trait RenderingBackend {
    fn info(&self) -> EngineInfo;
}

pub struct WryBackend;

impl RenderingBackend for WryBackend {
    fn info(&self) -> EngineInfo {
        EngineInfo {
            name: "Wry (WebView2 on Windows)",
            backend: "wry 0.50 / Edge WebView2",
            servo_migration_ready: true,
        }
    }
}
