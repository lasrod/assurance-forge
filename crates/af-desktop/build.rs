fn main() {
    tauri_build::build();
    // The tests that run Tauri's mock runtime (`tests/off_main.rs`) need the
    // application's manifest on Windows, as the application does: without
    // Common Controls 6 the test fails to start (STATUS_ENTRYPOINT_NOT_FOUND).
    // tauri-build links its resource into the binaries only; this links the
    // same resource into the tests. MSVC only, the toolchain CI and the
    // application use on Windows.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        if let Ok(out) = std::env::var("OUT_DIR") {
            let resource = std::path::Path::new(&out).join("resource.lib");
            if resource.is_file() {
                println!("cargo:rustc-link-arg-tests={}", resource.display());
            } else {
                println!(
                    "cargo:warning=no resource.lib from tauri-build: the tests on Tauri's mock runtime may not start"
                );
            }
        }
    }
}
