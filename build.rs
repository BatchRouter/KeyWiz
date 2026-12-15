fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/keywiz.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("assets/keywiz.ico")
        .set("ProductName", "KeyWiz")
        .set("FileDescription", "KeyWiz shortcut editor")
        .set("OriginalFilename", "keywiz.exe")
        .set("CompanyName", "BatchRouter")
        .compile_for("keywiz")
        .expect("compile KeyWiz Windows resources");
}
