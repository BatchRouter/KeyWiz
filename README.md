<p align="center"><img src=".github/wiz-mark.svg" width="96" height="96" alt=""></p>
<h1 align="center">KeyWiz</h1>
<p align="center">Give the ShellWiz actions you use most a shortcut of their own.</p>

## Install

**[Download the universal installer for KeyWiz (.ewz)](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/KeyWiz-Setup.ewz)**

This preview runs on Windows 11 (x64 and ARM64) and [Linux x64](#linux).

Open the file with [ExeWiz](https://batchrouter.github.io/ExeWiz/) and choose **Install**.

Or run this in PowerShell. It checks the setup against the list of checksums and installs KeyWiz for your account.

```powershell
irm https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/install.ps1 | iex
```

### Downloads

| System | Installer | Without installing |
| --- | --- | --- |
| Every system, with [ExeWiz](https://github.com/BatchRouter/ExeWiz) | [KeyWiz-Setup.ewz](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/KeyWiz-Setup.ewz) |  |
| Windows x64 | [Setup](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/keywiz-windows-x64-setup.exe) | [ZIP](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/KeyWiz-windows-x64.zip) |
| Windows ARM64 | [Setup](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/keywiz-windows-arm64-setup.exe) | [ZIP](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/KeyWiz-windows-arm64.zip) |

The ZIP runs without installing. Extract all files and open `keywiz.exe`. Compare a file with [SHA256SUMS](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/SHA256SUMS) before you open it. The programs are not signed by Microsoft, so SmartScreen can warn about them.

Install ShellWiz to run your assigned actions.

From a source checkout with Rust and Windows build tools, you can also run `cargo install --path . --locked` and launch keywiz.exe from Cargo’s bin directory.

[Website](https://batchrouter.github.io/KeyWiz/) · [Downloads](https://github.com/BatchRouter/KeyWiz/releases) · [Docs](https://batchrouter.github.io/KeyWiz/#quick-start) · [Contribute](CONTRIBUTING.md)

![KeyWiz showing editable keyboard shortcuts for ShellWiz and window layouts](docs/assets/app-preview.png)

Search and edit ShellWiz shortcuts.

## Quick start

1. Open KeyWiz from the Start menu and find an action such as **Open FileWiz**.
2. Select a key, add Shift if desired, and choose **Save shortcuts**.
3. Use the shortcut while ShellWiz is running. On Windows, to use it with the ShellWiz window closed, turn on **Keep shortcuts available when ShellWiz is closed** before saving.

For background shortcuts, install ShellWiz or place `ShellWiz.exe` beside `keywiz.exe`. KeyWiz can edit preferences on its own. ShellWiz registers the shortcuts and performs their actions.

If a saved shortcut shows **Choose keys**, its modifiers need repair. Pick **Ctrl + Alt**, **Ctrl + Shift** or **Ctrl + Alt + Shift** and resolve any remaining conflicts. Choose **Save shortcuts** to keep the repaired binding.

## Features

KeyWiz follows the settings border preference in ShellWiz. Outlines are on by default. Changing this preference leaves your shortcut assignments intact.

- Filter shortcuts by action or key, assign or clear a binding, and restore defaults.
- Check duplicate assignments before saving and see registration status reported by ShellWiz.
- Use ShellWiz Start, FileWiz, desktop and window controls from configurable Ctrl+Alt combinations. Windows shortcuts such as Alt+Tab and Win+E remain available.
- Settings are stored in `%LOCALAPPDATA%\KeyWiz\shortcuts.json` and shared with ShellWiz. If KeyWiz cannot read that file, saving keeps the old one as `shortcuts.unreadable.json` in the same folder.

## Linux

See the [Linux accessibility notes](docs/releases/0.2.5.md#linux-accessibility) for dependency checks.

| System | Installer | Without installing |
| --- | --- | --- |
| Linux x64 | [DEB](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/keywiz-linux-x64.deb), [RPM](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/keywiz-linux-x64.rpm) | [AppImage](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/keywiz-linux-x64.AppImage), [tar.gz](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/KeyWiz-linux-x64.tar.gz) |

The [Linux installer script](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/install.sh) checks the download against [SHA256SUMS](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.5/SHA256SUMS) before installing it for your account.

Run `keywiz` to edit the shortcuts. ShellWiz handles the actions, so the shortcuts you can use depend on the running ShellWiz session. To check the installed program without changing your shortcuts, run `keywiz --self-check`.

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

To see changes in the window while you write them, use [live mode](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/live.md) from CoreWiz.

## The Wiz family

Find related applications through [StartWiz](https://batchrouter.github.io/StartWiz/). [CoreWiz](https://github.com/BatchRouter/CoreWiz) provides shared libraries, and [ShellWiz](https://github.com/BatchRouter/ShellWiz) runs the shortcuts.

## License

KeyWiz is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the branch and checks. Use [SECURITY.md](SECURITY.md) for private vulnerability reports.
