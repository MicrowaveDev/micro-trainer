fn main() {
    println!("cargo:rustc-check-cfg=cfg(early_live)");
    if cfg!(feature = "whisper-cpu")
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64")
    {
        println!("cargo:rustc-cfg=early_live");
    }
    tauri_build::build()
}
