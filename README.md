# KeyWiz

KeyWiz edits Windows shortcuts for ShellWiz. It is part of the Wiz family from [BatchRouter](https://batchrouter.com). [Source repository](https://github.com/BatchRouter/KeyWiz)

## Install

On Windows 11, run this from a KeyWiz source checkout in PowerShell with Rust and the Windows build tools installed.

```powershell
cargo install --path . --locked
```

Run `keywiz.exe` from Cargo's bin directory or copy the executable to a folder of your choice for portable use.

## Quick start

1. Open `keywiz.exe` and find an action such as **Open FileWiz**.
2. Select a key, add Shift if desired, and choose **Save shortcuts**.
3. Use the shortcut while ShellWiz is running. To enable it with the ShellWiz window closed, turn on **Keep shortcuts available when ShellWiz is closed** before saving.

For background shortcuts, install ShellWiz or place `shellwiz.exe` beside `keywiz.exe`. KeyWiz can edit preferences on its own. ShellWiz registers the shortcuts and performs their actions.

## Features

- Filter shortcuts by action or key, assign or clear a binding, and restore defaults.
- Check duplicate assignments before saving and see registration status reported by ShellWiz.
- Use ShellWiz Start, FileWiz, desktop and window controls from configurable Ctrl+Alt combinations. Windows shortcuts such as Alt+Tab and Win+E remain available.
- Settings are stored in `%LOCALAPPDATA%\KeyWiz\shortcuts.json` and shared with ShellWiz.

## Research and benchmarks

The verification harness checks that the editor renders on a non-input Windows desktop without opening the real profile. The settings tests cover default bindings, conflict detection, and temporary-profile round trips.

## Build from source

Use stable Rust for Windows with the Microsoft C++ build tools and Windows SDK. Run the build and verification commands from PowerShell in the checkout.

```powershell
cargo build --release --locked --bin keywiz
cargo test --locked
.\target\release\keywiz.exe --self-check
```

The portable executable is `target\release\keywiz.exe`. The `--verify-ui` command requires a harness that launches KeyWiz on a non-input desktop. It captures its rendered frame to `evidence\keywiz.png` under the working directory.

## The Wiz family

Find related applications through [StartWiz](https://batchrouter.github.io/StartWiz/). [CoreWiz](https://github.com/BatchRouter/CoreWiz) provides shared libraries, and [ShellWiz](https://github.com/BatchRouter/ShellWiz) runs the shortcuts.

## License

KeyWiz is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.


## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the branch and checks. Use [SECURITY.md](SECURITY.md) for private vulnerability reports.
