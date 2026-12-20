use criterion::{black_box, criterion_group, criterion_main, Criterion};
use network_manager::{resolve_address_input, NetworkConfig};
use privacy_engine::PrivacyEngine;
use tab_manager::TabManager;

fn bench_privacy_filter(c: &mut Criterion) {
    let engine = PrivacyEngine::new(None);
    c.bench_function("privacy_should_block_tracker", |b| {
        b.iter(|| {
            engine.should_block(
                black_box("https://www.google-analytics.com/analytics.js"),
                black_box("https://example.com/"),
                black_box("script"),
            )
        })
    });
}

fn bench_url_resolution(c: &mut Criterion) {
    let cfg = NetworkConfig::default();
    c.bench_function("network_resolve_address_input", |b| {
        b.iter(|| resolve_address_input(black_box("http://example.com/test"), &cfg))
    });
}

fn bench_tab_manager(c: &mut Criterion) {
    c.bench_function("tab_manager_create_10_tabs", |b| {
        b.iter(|| {
            let mut tm = TabManager::new();
            for i in 0..10 {
                tm.create_tab(&format!("https://example.com/{i}"), "Example", false);
            }
        })
    });
}

criterion_group!(benches, bench_privacy_filter, bench_url_resolution, bench_tab_manager);
criterion_main!(benches);
