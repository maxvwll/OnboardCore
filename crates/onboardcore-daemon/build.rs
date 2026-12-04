fn main() {
    println!("cargo:rerun-if-changed=../../apps/desktop/icons/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        tauri_winres::WindowsResource::new()
            .set_icon("../../apps/desktop/icons/icon.ico")
            .compile()
            .expect("Ícone do daemon");
    }
}
