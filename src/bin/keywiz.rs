#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => keywiz::run_editor(false),
        [arg] if arg == "--version" => {
            println!("keywiz {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        [arg] if arg == "--self-check" => keywiz::self_check(),
        [arg] if arg == "--verify-ui" => keywiz::run_editor(true),
        _ => Err("Usage: keywiz [--version | --self-check | --verify-ui]".into()),
    };
    if let Err(error) = result {
        #[cfg(windows)]
        if args.is_empty() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
            let text: Vec<_> = error.encode_utf16().chain([0]).collect();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::core::w!("KeyWiz"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        eprintln!("{error}");
        std::process::exit(1);
    }
}
