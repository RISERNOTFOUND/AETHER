fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // EventRegister/EventWriteTransfer (ETW) and Reg* registry APIs live in advapi32.lib.
    // Gate on the *target* OS: build scripts run on the host, so cfg!(windows) would be wrong
    // when cross-compiling.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=advapi32");
    }
}
