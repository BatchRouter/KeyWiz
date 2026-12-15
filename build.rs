use std::path::PathBuf;

#[path = "src/logo_pixels.rs"]
mod logo_pixels;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/logo_pixels.rs");
    println!("cargo:rerun-if-changed=assets/keywiz.rgba");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // A 64 × 64 BGRA ICO with the legacy AND mask expected by Windows.
    let mut icon = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for field in [
        40u32 + 64 * 64 * 4 + 8 * 64,
        22,
        40,
        64,
        128,
        0x00200001,
        0,
        64 * 64 * 4,
        0,
        0,
        0,
        0,
    ] {
        icon.extend(field.to_le_bytes());
    }
    for row in logo_pixels::pixels()
        .as_chunks::<{ 64 * 4 }>()
        .0
        .iter()
        .rev()
    {
        for pixel in row.as_chunks::<4>().0 {
            icon.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    icon.extend([0u8; 8 * 64]);
    let path = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"))
        .join("keywiz.ico");
    std::fs::write(&path, icon).expect("write KeyWiz icon");

    winresource::WindowsResource::new()
        .set_icon(path.to_str().expect("Unicode KeyWiz icon path"))
        .set("ProductName", "KeyWiz")
        .set("FileDescription", "KeyWiz shortcut editor")
        .set("OriginalFilename", "keywiz.exe")
        .set("CompanyName", "BatchRouter")
        .compile_for("keywiz")
        .expect("compile KeyWiz Windows resources");
}
