fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        cc::Build::new()
            .file("managed/window-controller.c")
            .warnings(true)
            .compile("managed_window_controller");
        println!("cargo:rustc-link-lib=X11");
    }
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&["engine_request", "smoke_report"]),
    ))
    .expect("Tauri build configuration failed");
}
