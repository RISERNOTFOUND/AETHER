mod app;
mod icon;
mod downloads;
mod ipc;
mod paths;
mod views;

use tracing_subscriber::EnvFilter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting Project Aether v{}", env!("CARGO_PKG_VERSION"));
    app::run()
}
