//! Shared shortcut preferences and the KeyWiz editor.

mod editor;
mod keys;
mod logo_pixels;

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use keys::*;

pub use editor::run_editor;

pub fn configure_ui(ctx: &egui::Context, isolated: bool) {
    if isolated {
        wiz_ui::configure_product_local(ctx, wiz_ui::Product::KeyWiz);
    } else {
        wiz_ui::configure_product(ctx, wiz_ui::Product::KeyWiz);
    }
}

fn desktop_icon() -> egui::IconData {
    egui::IconData {
        rgba: logo_pixels::pixels(),
        width: 64,
        height: 64,
    }
}

fn save_screenshot(path: &Path, image: &egui::ColorImage) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(
        io::BufWriter::new(file),
        image.width() as u32,
        image.height() as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    let bytes: Vec<_> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    writer.write_image_data(&bytes).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Start,
    FileWiz,
    ShowDesktop,
    Settings,
    Notifications,
    TaskManager,
    SnapLayouts,
    SnapLeft,
    SnapRight,
    Maximize,
    Restore,
    KeyWiz,
}

impl Action {
    pub const ALL: [Self; 12] = [
        Self::Start,
        Self::FileWiz,
        Self::ShowDesktop,
        Self::Settings,
        Self::Notifications,
        Self::TaskManager,
        Self::KeyWiz,
        Self::SnapLayouts,
        Self::SnapLeft,
        Self::SnapRight,
        Self::Maximize,
        Self::Restore,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Start => "ShellWiz Start",
            Self::FileWiz => "Open FileWiz",
            Self::ShowDesktop => "Show desktop",
            Self::Settings => "ShellWiz settings",
            Self::Notifications => "Notifications",
            Self::TaskManager => "Task Manager",
            Self::SnapLayouts => "Snap layouts",
            Self::SnapLeft => "Snap left",
            Self::SnapRight => "Snap right",
            Self::Maximize => "Maximize window",
            Self::Restore => "Restore window",
            Self::KeyWiz => "Open KeyWiz",
        }
    }

    pub const fn default_shortcut(self) -> Shortcut {
        let (key, shift) = match self {
            Self::Start => (VK_SPACE, false),
            Self::FileWiz => (b'F' as u16, false),
            Self::ShowDesktop => (b'D' as u16, false),
            Self::Settings => (b'I' as u16, false),
            Self::Notifications => (b'N' as u16, false),
            Self::TaskManager => (b'T' as u16, false),
            Self::SnapLayouts => (b'Z' as u16, false),
            Self::SnapLeft => (VK_LEFT, true),
            Self::SnapRight => (VK_RIGHT, true),
            Self::Maximize => (VK_UP, true),
            Self::Restore => (VK_DOWN, true),
            Self::KeyWiz => (b'K' as u16, false),
        };
        Shortcut {
            ctrl: true,
            alt: true,
            shift,
            key,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: u16,
}

impl Shortcut {
    pub fn windows_modifiers(self) -> u32 {
        let mut flags = 0;
        if self.ctrl {
            flags |= MOD_CONTROL;
        }
        if self.alt {
            flags |= MOD_ALT;
        }
        if self.shift {
            flags |= MOD_SHIFT;
        }
        flags
    }

    pub fn label(self) -> String {
        let mut keys = Vec::new();
        if self.ctrl {
            keys.push("Ctrl".to_owned());
        }
        if self.alt {
            keys.push("Alt".to_owned());
        }
        if self.shift {
            keys.push("Shift".to_owned());
        }
        keys.push(key_label(self.key).unwrap_or_else(|| format!("Key {}", self.key)));
        keys.join(" + ")
    }

    fn problem(self) -> Option<&'static str> {
        if !self.ctrl || (!self.alt && !self.shift) {
            return Some("Choose Ctrl with Alt, Shift, or both.");
        }
        if !self.alt
            && matches!(
                self.key,
                VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
            )
        {
            return Some("Include Alt to leave text selection shortcuts available.");
        }
        if key_label(self.key).is_none() {
            return Some("Choose an available key. Windows and recovery shortcuts stay reserved.");
        }
        if !self.shift && matches!(self.key, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
            return Some("Include Shift with arrow keys to avoid display rotation shortcuts.");
        }
        if !self.shift
            && matches!(
                self.key,
                0x32 | 0x33 | 0x37..=0x39 | 0x30 | 0x45 | 0x4D | 0x51
            )
        {
            return Some("Include Shift with this key to leave common AltGr characters available.");
        }
        None
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct Settings {
    pub apply_when_closed: bool,
    bindings: BTreeMap<Action, Option<Shortcut>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            apply_when_closed: false,
            bindings: Action::ALL
                .into_iter()
                .map(|action| (action, Some(action.default_shortcut())))
                .collect(),
        }
    }
}

impl Settings {
    pub fn read() -> Result<Self, String> {
        Self::read_from(&settings_directory()?.join("shortcuts.json"))
    }

    /// Returns where a file that could not be read was set aside.
    pub fn save(&self) -> Result<Option<PathBuf>, String> {
        self.write_to(&settings_directory()?.join("shortcuts.json"))
    }

    fn read_unchecked() -> Result<Self, String> {
        Self::parse(&settings_directory()?.join("shortcuts.json"))
    }

    pub fn binding(&self, action: Action) -> Option<Shortcut> {
        self.bindings
            .get(&action)
            .copied()
            .unwrap_or_else(|| Some(action.default_shortcut()))
    }

    pub fn bindings(&self) -> impl Iterator<Item = (Action, Shortcut)> + '_ {
        Action::ALL
            .into_iter()
            .filter_map(|action| self.binding(action).map(|shortcut| (action, shortcut)))
    }

    pub fn set_binding(&mut self, action: Action, shortcut: Option<Shortcut>) {
        self.bindings.insert(action, shortcut);
    }

    pub fn issue(&self, action: Action) -> Option<String> {
        let shortcut = self.binding(action)?;
        if let Some(problem) = shortcut.problem() {
            return Some(problem.to_owned());
        }
        self.bindings()
            .find(|&(other, binding)| other != action && binding == shortcut)
            .map(|(other, _)| format!("Already assigned to {}.", other.label()))
    }

    fn validate(&self) -> Result<(), String> {
        for action in Action::ALL {
            if let Some(message) = self.issue(action) {
                return Err(format!("{} — {message}", action.label()));
            }
        }
        Ok(())
    }

    fn read_from(path: &Path) -> Result<Self, String> {
        let settings = Self::parse(path)?;
        settings.validate()?;
        Ok(settings)
    }

    /// Reads without checking the shortcuts, so that the editor can show a
    /// conflict and let the person fix it.
    fn parse(path: &Path) -> Result<Self, String> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(format!("Reading KeyWiz settings: {error}")),
        };
        serde_json::from_slice(&bytes).map_err(|error| format!("Reading KeyWiz settings: {error}"))
    }

    fn write_to(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        self.validate()?;
        let parent = path
            .parent()
            .ok_or("KeyWiz settings have no profile directory.")?;
        let body = serde_json::to_vec_pretty(self)
            .map_err(|error| format!("Encoding KeyWiz settings: {error}"))?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("Creating the KeyWiz directory: {error}"))?;
        let temporary = parent.join(format!("shortcuts.{}.tmp", temporary_suffix()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| format!("Creating temporary KeyWiz settings: {error}"))?;
        let written = file.write_all(&body).and_then(|()| file.sync_all());
        drop(file);
        // A file KeyWiz cannot read may hold shortcuts worth keeping.
        let aside = Self::read_from(path).is_err().then(|| {
            let first = parent.join("shortcuts.unreadable.json");
            if first.exists() {
                parent.join(format!("shortcuts.unreadable.{}.json", temporary_suffix()))
            } else {
                first
            }
        });
        let replaced = written.and_then(|()| {
            if let Some(aside) = &aside {
                fs::rename(path, aside)?;
            }
            fs::rename(&temporary, path)
        });
        if let Err(error) = replaced {
            let _ = fs::remove_file(&temporary);
            return Err(format!("Saving KeyWiz settings: {error}"));
        }
        Ok(aside)
    }
}

fn settings_directory() -> Result<PathBuf, String> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    #[cfg(windows)]
    let base = absolute("LOCALAPPDATA");
    #[cfg(target_os = "macos")]
    let base = absolute("HOME").map(|home| home.join("Library/Application Support"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let base =
        absolute("XDG_CONFIG_HOME").or_else(|| absolute("HOME").map(|home| home.join(".config")));
    base.map(|path| path.join("KeyWiz"))
        .ok_or_else(|| "The local settings directory is unavailable.".to_owned())
}

fn temporary_suffix() -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "{}-{time}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )
}

fn key_label(key: u16) -> Option<String> {
    let name = match key {
        VK_SPACE => "Space",
        VK_RETURN => "Enter",
        VK_HOME => "Home",
        VK_END => "End",
        VK_PRIOR => "Page Up",
        VK_NEXT => "Page Down",
        VK_LEFT => "Left",
        VK_RIGHT => "Right",
        VK_UP => "Up",
        VK_DOWN => "Down",
        0x30..=0x39 | 0x41..=0x5A => {
            return char::from_u32(u32::from(key)).map(|key| key.to_string());
        }
        0x70..=0x79 => return Some(format!("F{}", key - 0x6F)),
        _ => return None,
    };
    Some(name.to_owned())
}

fn supported_keys() -> impl Iterator<Item = u16> {
    [
        VK_SPACE, VK_RETURN, VK_HOME, VK_END, VK_PRIOR, VK_NEXT, VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN,
    ]
    .into_iter()
    .chain(0x41..=0x5A)
    .chain(0x30..=0x39)
    .chain(0x70..=0x79)
}

pub fn self_check() -> Result<(), String> {
    let settings = Settings::default();
    settings.validate()?;
    let bytes = serde_json::to_vec(&settings).map_err(|error| error.to_string())?;
    let restored: Settings = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if restored != settings {
        return Err("KeyWiz defaults changed during a settings round trip.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_distinct_and_leave_system_keys_available() {
        self_check().unwrap();
        let defaults = Settings::default();
        assert_eq!(defaults.bindings().count(), Action::ALL.len());
        for action in [
            Action::SnapLeft,
            Action::SnapRight,
            Action::Maximize,
            Action::Restore,
        ] {
            assert!(defaults.binding(action).unwrap().shift);
        }
    }

    #[test]
    fn alternate_modifiers_remain_explicit_and_protect_text_selection() {
        let mut shortcut = Action::Start.default_shortcut();
        shortcut.alt = false;
        assert!(shortcut.problem().is_some());
        shortcut.shift = true;
        assert!(shortcut.problem().is_none());
        shortcut.key = VK_LEFT;
        assert!(shortcut.problem().is_some());
    }

    #[test]
    fn detects_duplicate_and_reserved_keys() {
        let mut settings = Settings::default();
        settings.set_binding(Action::FileWiz, settings.binding(Action::Start));
        assert!(
            settings
                .issue(Action::FileWiz)
                .unwrap()
                .contains("ShellWiz Start")
        );
        let mut reserved = Action::FileWiz.default_shortcut();
        reserved.key = 0x7A; // F11 is reserved for desktop recovery.
        settings.set_binding(Action::FileWiz, Some(reserved));
        assert!(settings.validate().is_err());
    }

    #[test]
    fn round_trips_and_replaces_a_temporary_profile() {
        let directory = std::env::temp_dir().join(format!("KeyWiz-test-{}", temporary_suffix()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("shortcuts.json");
        let result = (|| {
            let mut settings = Settings::read_from(&path)?;
            settings.write_to(&path)?;
            settings.apply_when_closed = true;
            settings.set_binding(Action::Start, None);
            settings.write_to(&path)?;
            if Settings::read_from(&path)? != settings {
                return Err("The temporary KeyWiz profile did not round-trip.".to_owned());
            }
            fs::write(&path, "{broken").map_err(|error| error.to_string())?;
            if Settings::read_from(&path).is_ok() {
                return Err("Malformed KeyWiz settings were accepted.".to_owned());
            }
            Ok(())
        })();
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&directory).unwrap();
        result.unwrap();
    }

    #[test]
    fn a_file_that_cannot_be_read_is_set_aside_before_saving() {
        let directory = std::env::temp_dir().join(format!("KeyWiz-test-{}", temporary_suffix()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("shortcuts.json");

        let mut conflict = Settings::default();
        conflict.set_binding(Action::FileWiz, conflict.binding(Action::Start));
        let conflict = serde_json::to_string(&conflict).unwrap();
        fs::write(&path, &conflict).unwrap();
        assert!(Settings::read_from(&path).is_err());
        assert!(
            Settings::parse(&path)
                .unwrap()
                .issue(Action::FileWiz)
                .is_some()
        );
        let first = Settings::default().write_to(&path).unwrap().unwrap();
        assert_eq!(first, directory.join("shortcuts.unreadable.json"));

        fs::write(&path, "{broken").unwrap();
        let second = Settings::default().write_to(&path).unwrap().unwrap();
        assert_eq!(fs::read_to_string(&first).unwrap(), conflict);
        assert_eq!(fs::read_to_string(&second).unwrap(), "{broken");
        assert_eq!(Settings::default().write_to(&path).unwrap(), None);
        fs::remove_dir_all(directory).unwrap();
    }
}
