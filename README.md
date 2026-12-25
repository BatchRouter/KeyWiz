<p align="center"><img src=".github/wiz-mark.svg" width="96" height="96" alt=""></p>
<h1 align="center">KeyWiz</h1>
<p align="center">Give the ShellWiz actions you use most a shortcut of their own.</p>

## Install

**[Download the universal installer for KeyWiz (.ewz)](https://github.com/BatchRouter/StartWiz/releases/latest/download/StartWiz-Setup.ewz)**

Windows 11 x64 only.

Open the file with [ExeWiz](https://batchrouter.github.io/ExeWiz/). In StartWiz, select KeyWiz and choose **Install**. The download requires an internet connection. [Installer SHA-256 checksums](https://github.com/BatchRouter/StartWiz/releases/latest/download/SHA256SUMS)


---

**Windows 11 x64 · v0.1.5 preview**

Run in PowerShell from the folder where you want the preview files.

```powershell
& {
    $ErrorActionPreference = 'Stop'
    $folder = (New-Item -ItemType Directory ('KeyWiz-v0.1.5-' + [guid]::NewGuid().ToString('N').Substring(0, 8))).FullName
    $zip = Join-Path $folder 'KeyWiz-windows-x64.zip'
    Invoke-WebRequest 'https://github.com/BatchRouter/KeyWiz/releases/download/v0.1.5/KeyWiz-windows-x64.zip' -UseBasicParsing -OutFile $zip
    $sums = Join-Path $folder 'SHA256SUMS'
    Invoke-WebRequest 'https://github.com/BatchRouter/KeyWiz/releases/download/v0.1.5/SHA256SUMS' -UseBasicParsing -OutFile $sums
    $expected = ((Get-Content -LiteralPath $sums) -match 'KeyWiz-windows-x64\.zip$' -split '\s+')[0]
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) { throw 'ZIP checksum mismatch' }
    Expand-Archive -LiteralPath $zip -DestinationPath $folder
    & (Join-Path $folder 'KeyWiz.exe')
}
```

This is the portable preview. Open KeyWiz.exe again from the extracted folder. Install ShellWiz to run your assigned actions. [Download ZIP](https://github.com/BatchRouter/KeyWiz/releases/download/v0.1.5/KeyWiz-windows-x64.zip) · [SHA-256 manifest](https://github.com/BatchRouter/KeyWiz/releases/download/v0.1.5/SHA256SUMS)

From a source checkout with Rust and Windows build tools, you can also run `cargo install --path . --locked` and launch keywiz.exe from Cargo’s bin directory.

[Website](https://batchrouter.github.io/KeyWiz/) · [Downloads](https://github.com/BatchRouter/KeyWiz/releases) · [Docs](https://batchrouter.github.io/KeyWiz/#quick-start) · [Contribute](CONTRIBUTING.md)

![KeyWiz showing editable keyboard shortcuts for ShellWiz and window layouts](docs/assets/app-preview.png)

Search and edit ShellWiz shortcuts.

## Quick start

1. Open `keywiz.exe` and find an action such as **Open FileWiz**.
2. Select a key, add Shift if desired, and choose **Save shortcuts**.
3. Use the shortcut while ShellWiz is running. On Windows, to use it with the ShellWiz window closed, turn on **Keep shortcuts available when ShellWiz is closed** before saving.

For background shortcuts, install ShellWiz or place `shellwiz.exe` beside `keywiz.exe`. KeyWiz can edit preferences on its own. ShellWiz registers the shortcuts and performs their actions.

## Features

- Filter shortcuts by action or key, assign or clear a binding, and restore defaults.
- Check duplicate assignments before saving and see registration status reported by ShellWiz.
- Use ShellWiz Start, FileWiz, desktop and window controls from configurable Ctrl+Alt combinations. Windows shortcuts such as Alt+Tab and Win+E remain available.
- Settings are stored in `%LOCALAPPDATA%\KeyWiz\shortcuts.json` and shared with ShellWiz. If KeyWiz cannot read that file, saving keeps the old one as `shortcuts.unreadable.json` in the same folder.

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
