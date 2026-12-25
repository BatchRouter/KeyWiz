use std::process::Command;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use eframe::egui;
use wiz_ui::settings::{SettingsPage, SettingsState, settings_card, settings_view};
use wiz_ui::{Button, Header, Product, icons::Icon};
fn colors() -> wiz_ui::Palette {
    wiz_ui::theme::current(Product::KeyWiz)
}
use super::{Action, Settings, key_label, self_check, settings_directory, supported_keys};

pub fn run_editor(verify: bool) -> Result<(), String> {
    let (results, result) = mpsc::channel();
    if verify {
        require_inactive_desktop()?;
        self_check()?;
    }

    let options = eframe::NativeOptions {
        viewport: wiz_ui::frameless(egui::ViewportBuilder::default())
            .with_inner_size([930.0, 740.0])
            .with_min_inner_size([670.0, 480.0])
            .with_icon(crate::desktop_icon())
            .with_active(!verify),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "KeyWiz",
        options,
        Box::new(move |cc| {
            if verify {
                require_inactive_desktop()?;
            }
            crate::configure_ui(&cc.egui_ctx, verify);
            Ok(Box::new(Editor::new(verify.then_some(results))))
        }),
    )
    .map_err(|error| format!("Opening KeyWiz: {error}"))?;

    if verify {
        return result
            .try_recv()
            .map_err(|_| "KeyWiz closed before the render check finished.")?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn require_inactive_desktop() -> Result<(), String> {
    Err("KeyWiz render verification runs on a disposable Windows desktop only.".into())
}

#[cfg(windows)]
fn require_inactive_desktop() -> Result<(), String> {
    use std::{io, mem::size_of, ptr::null_mut};
    use windows_sys::Win32::System::StationsAndDesktops::{
        GetThreadDesktop, GetUserObjectInformationW, UOI_IO,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;

    let desktop = unsafe { GetThreadDesktop(GetCurrentThreadId()) };
    let mut active = 1i32;
    if desktop.is_null()
        || unsafe {
            GetUserObjectInformationW(
                desktop,
                UOI_IO,
                (&mut active as *mut i32).cast(),
                size_of::<i32>() as u32,
                null_mut(),
            )
        } == 0
    {
        return Err(format!(
            "Checking the KeyWiz verification desktop: {}",
            io::Error::last_os_error()
        ));
    }
    if active != 0 {
        return Err("KeyWiz render verification requires a non-input Windows desktop.".into());
    }
    Ok(())
}

struct Verification {
    result: Sender<Result<(), String>>,
    started: Instant,
    requested_frame: bool,
}

struct Editor {
    settings: SettingsState,
    filter: String,
    draft: Settings,
    saved: Option<Settings>,
    notice: Option<(String, bool)>,
    runtime: String,
    last_status_read: Option<Instant>,
    verification: Option<Verification>,
}

impl Editor {
    fn new(verify: Option<Sender<Result<(), String>>>) -> Self {
        let checking = verify.is_some();
        let loaded = if checking {
            Ok(Settings::default())
        } else {
            Settings::read()
        };
        let (draft, saved, notice) = match loaded {
            Ok(settings) => (settings.clone(), Some(settings), None),
            Err(error) => {
                let (draft, help) = match Settings::read_unchecked() {
                    Ok(draft) => (draft, "Change the shortcuts that are marked, then save."),
                    Err(_) => (Settings::default(), "The defaults are shown."),
                };
                let notice = format!("{error} {help} Saving keeps your old file.");
                (draft, None, Some((notice, true)))
            }
        };
        Self {
            settings: SettingsState::on_page("shortcuts"),
            filter: String::new(),
            draft,
            saved,
            notice,
            runtime: String::new(),
            last_status_read: None,
            verification: verify.map(|result| Verification {
                result,
                started: Instant::now(),
                requested_frame: false,
            }),
        }
    }

    fn reload(&mut self) {
        match Settings::read() {
            Ok(settings) => {
                self.draft = settings.clone();
                self.saved = Some(settings);
                self.notice = Some(("Reloaded saved shortcuts.".into(), false));
            }
            Err(error) => self.notice = Some((error, true)),
        }
    }

    fn save(&mut self) {
        match self.draft.save() {
            Ok(aside) => {
                self.saved = Some(self.draft.clone());
                let (mut notice, error) = if BACKGROUND && self.draft.apply_when_closed {
                    match start_background_owner() {
                        Ok(()) => (
                            "Saved shortcuts. Starting the background shortcut service.".into(),
                            false,
                        ),
                        Err(error) => (format!("Shortcuts were saved. {error}"), true),
                    }
                } else {
                    ("Saved shortcuts.".into(), false)
                };
                if let Some(aside) = aside {
                    notice = format!(
                        "{notice} The file KeyWiz could not read is kept as {}.",
                        aside.display()
                    );
                }
                self.notice = Some((notice, error));
            }
            Err(error) => self.notice = Some((error, true)),
        }
    }

    fn refresh_runtime_status(&mut self) {
        if self
            .last_status_read
            .is_some_and(|last| last.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.last_status_read = Some(Instant::now());
        self.runtime = settings_directory()
            .ok()
            .and_then(|path| std::fs::read_to_string(path.join("runtime.txt")).ok())
            .unwrap_or_default();
    }

    fn edit_shortcut(&mut self, ui: &mut egui::Ui, action: Action) {
        let initial = self.draft.binding(action);
        let mut current = initial;
        ui.push_id(action.label(), |ui| {
            let row_width = ui.available_width();
            ui.allocate_ui_with_layout(
                egui::vec2(row_width, wiz_ui::CONTROL_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2((row_width - 270.).max(95.), wiz_ui::CONTROL_HEIGHT),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(egui::Label::new(action.label()).truncate())
                                .on_hover_text(action.label())
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut key = current.map(|shortcut| shortcut.key);
                        egui::ComboBox::from_id_salt("key")
                            .width(102.0)
                            .selected_text(
                                key.and_then(key_label)
                                    .unwrap_or_else(|| "Unassigned".to_owned()),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut key, None, "Unassigned");
                                for item in supported_keys() {
                                    if let Some(label) = key_label(item) {
                                        ui.selectable_value(&mut key, Some(item), label);
                                    }
                                }
                            });
                        current = key.map(|key| super::Shortcut {
                            key,
                            ..initial.unwrap_or_else(|| action.default_shortcut())
                        });
                        if let Some(shortcut) = &mut current {
                            ui.label(egui::RichText::new("+").color(colors().muted));
                            let mut modifiers = (shortcut.alt, shortcut.shift);
                            let options = [
                                ((true, false), "Ctrl + Alt"),
                                ((false, true), "Ctrl + Shift"),
                                ((true, true), "Ctrl + Alt + Shift"),
                            ];
                            let selected = options
                                .iter()
                                .find(|(pair, _)| *pair == modifiers)
                                .map_or("Choose keys", |(_, name)| *name);
                            egui::ComboBox::from_id_salt("modifiers")
                                .width(126.)
                                .selected_text(selected)
                                .show_ui(ui, |ui| {
                                    for (value, label) in options {
                                        ui.selectable_value(&mut modifiers, value, label);
                                    }
                                });
                            (shortcut.alt, shortcut.shift) = modifiers;
                        }
                    });
                },
            );
        });
        if current != initial {
            self.draft.set_binding(action, current);
        }
    }

    fn check_render(&mut self, ctx: &egui::Context) {
        let Some(check) = self.verification.as_mut() else {
            return;
        };
        let result = if check.started.elapsed() > Duration::from_secs(8) {
            Some(Err(
                "KeyWiz did not render a verification frame before the deadline.".to_owned(),
            ))
        } else if let Err(error) = require_inactive_desktop() {
            Some(Err(error))
        } else if let Some(image) = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        }) {
            let varied = image
                .pixels
                .first()
                .is_some_and(|first| image.pixels.iter().any(|pixel| pixel != first));
            Some(if image.size[0] >= 100 && image.size[1] >= 100 && varied {
                crate::save_screenshot(std::path::Path::new("evidence/keywiz.png"), &image)
                    .map_err(|error| error.to_string())
            } else {
                Err("KeyWiz returned an empty or uniform verification frame.".to_owned())
            })
        } else {
            if check.started.elapsed() > Duration::from_millis(250) && !check.requested_frame {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                check.requested_frame = true;
            }
            None
        };
        if let Some(result) = result {
            let _ = check.result.send(result);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}

const PAGES: &[SettingsPage<'_>] = &[
    SettingsPage {
        id: "shortcuts",
        title: "Shortcuts",
        keywords: &[
            "keys", "hotkey", "launch", "modifier", "snap", "window", "binding",
        ],
    },
    SettingsPage {
        id: "behavior",
        title: "Behavior",
        keywords: &["background", "runtime", "registration", "status", "closed"],
    },
];

impl Editor {
    fn shortcuts(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 90.).max(95.);
            let response = ui.add(
                wiz_ui::text_edit(ui, &mut self.filter)
                    .desired_width(width)
                    .hint_text("Find an action or key combination"),
            );
            if ui
                .add_enabled(!self.filter.is_empty(), Button::quiet(Icon::Close, "Clear"))
                .clicked()
            {
                self.filter.clear();
                response.request_focus();
            }
        });
        let boundary = Action::ALL
            .iter()
            .position(|action| *action == Action::SnapLayouts)
            .unwrap_or(Action::ALL.len());
        let (shell, window) = Action::ALL.split_at(boundary);
        let mut shown = false;
        for (title, items) in [("Shell shortcuts", shell), ("Window shortcuts", window)] {
            let filtered: Vec<_> = items
                .iter()
                .copied()
                .filter(|&action| matches_filter(&self.draft, action, &self.filter))
                .collect();
            if filtered.is_empty() {
                continue;
            }
            shown = true;
            ui.add_space(8.);
            settings_card(ui, title, None, |ui| {
                for action in filtered {
                    self.edit_shortcut(ui, action);
                    if let Some(issue) = self.draft.issue(action) {
                        ui.colored_label(ui.visuals().error_fg_color, issue);
                    }
                }
            });
        }
        if !shown {
            ui.label("No shortcuts match. Try an action name or press Clear.");
        }
    }

    fn behavior(&mut self, ui: &mut egui::Ui, verify: bool) {
        if BACKGROUND {
            settings_card(
                ui,
                "Background shortcuts",
                Some("Save changes to apply this preference."),
                |ui| {
                    wiz_ui::switch(
                        ui,
                        &mut self.draft.apply_when_closed,
                        "Keep shortcuts available when ShellWiz is closed",
                    );
                    if !verify
                        && self.draft.apply_when_closed
                        && ui
                            .add_enabled(
                                self.saved.as_ref() == Some(&self.draft),
                                Button::secondary(Icon::Play, "Start background shortcuts"),
                            )
                            .clicked()
                    {
                        self.notice = Some(match start_background_owner() {
                            Ok(()) => ("Starting background shortcuts.".into(), false),
                            Err(error) => (error, true),
                        });
                    }
                },
            );
            ui.add_space(8.);
        }
        settings_card(ui, "Registration status", None, |ui| {
            if self.runtime.trim().is_empty() {
                ui.weak("Status appears while ShellWiz owns shortcuts.");
            } else {
                ui.monospace(self.runtime.trim());
            }
        });
    }
}

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let verify = self.verification.is_some();
        if !verify {
            self.refresh_runtime_status();
        }
        let ctx = ui.ctx().clone();
        ui.painter().rect_filled(ui.max_rect(), 0, colors().bg);
        // Next to the name and the main button there is room for icons only in a small window.
        let names = ui.available_width() >= 760.0;
        let short = move |icon, label| {
            let button = Button::quiet(icon, label);
            if names { button } else { button.icon_only() }
        };
        Header::new(Product::KeyWiz)
            .window()
            .show_inside(ui, |bar| {
                bar.leading(|ui| {
                    if ui
                        .add(Button::icon(Icon::Settings, "Settings (Ctrl+,)"))
                        .clicked()
                    {
                        self.settings.select("shortcuts");
                    }
                });
                bar.trailing(|ui| {
                    let ready =
                        self.saved.as_ref() != Some(&self.draft) && self.draft.validate().is_ok();
                    if ui
                        .add_enabled(ready, Button::primary(Icon::Check, "Save shortcuts"))
                        .clicked()
                        && !verify
                    {
                        self.save();
                    }
                    if ui.add(short(Icon::Refresh, "Reload")).clicked() && !verify {
                        self.reload();
                    }
                    if ui.add(short(Icon::Recovery, "Restore defaults")).clicked() {
                        self.draft = Settings::default();
                        self.notice = None;
                    }
                });
            });
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
            self.settings.select("shortcuts");
        }
        egui::Frame::new()
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                if let Some((notice, error)) = &self.notice {
                    ui.colored_label(
                        if *error {
                            ui.visuals().error_fg_color
                        } else {
                            ui.visuals().text_color()
                        },
                        notice,
                    );
                }
                let mut state = std::mem::take(&mut self.settings);
                settings_view(ui, &mut state, PAGES, |ui, id| match id {
                    "shortcuts" => self.shortcuts(ui),
                    "behavior" => self.behavior(ui, verify),
                    _ => {}
                });
                self.settings = state;
            });
        if verify {
            self.check_render(&ctx);
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
}

fn matches_filter(settings: &Settings, action: Action, filter: &str) -> bool {
    if filter.trim().is_empty() {
        return true;
    }
    let keys = settings
        .binding(action)
        .map_or_else(|| "Unassigned".to_owned(), |key| key.label());
    let action_name = action.label();
    wiz_ui::settings::SettingsPage {
        id: action_name,
        title: action_name,
        keywords: &[&keys],
    }
    .matches(&filter.replace('+', " "))
}

#[test]
fn shortcut_filter_combines_action_and_current_keys() {
    let mut profile = Settings::default();
    assert!(matches_filter(
        &profile,
        Action::Start,
        "start ctrl+alt+SPACE"
    ));
    assert!(matches_filter(
        &profile,
        Action::SnapRight,
        "Shift snap right"
    ));
    assert!(!matches_filter(&profile, Action::SnapRight, "snap left"));
    profile.set_binding(Action::Start, None);
    assert!(!matches_filter(&profile, Action::Start, "Space"));
    assert!(matches_filter(&profile, Action::Start, "unassigned"));
}

/// Only the Windows ShellWiz has a process for the shortcuts alone.
const BACKGROUND: bool = cfg!(windows);
const SHELL: &str = if cfg!(windows) {
    "shellwiz.exe"
} else {
    "shellwiz"
};

/// StartWiz unpacks every version of ShellWiz into a folder of its own.
#[cfg(windows)]
fn newest_from_startwiz(local: &std::path::Path) -> Option<std::path::PathBuf> {
    let versions = local.join("StartWiz").join("Portable").join("ShellWiz");
    std::fs::read_dir(versions)
        .ok()?
        .flatten()
        .map(|version| version.path().join(SHELL))
        .filter(|program| program.is_file())
        .max_by_key(|program| {
            let folder = program.parent()?.metadata().ok()?;
            folder.modified().ok()
        })
}

fn start_background_owner() -> Result<(), String> {
    let beside = std::env::current_exe()
        .map_err(|error| format!("Finding ShellWiz: {error}"))?
        .with_file_name(SHELL);
    #[cfg(not(windows))]
    let installed = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|directory| directory.join(SHELL))
            .find(|candidate| candidate.is_absolute() && candidate.is_file())
    });
    #[cfg(windows)]
    let installed = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .into_iter()
        .flat_map(|local| {
            let own_setup = local.join("Programs").join("ShellWiz").join(SHELL);
            std::iter::once(own_setup).chain(newest_from_startwiz(&local))
        });
    let mut failure = None;
    for candidate in std::iter::once(beside).chain(installed) {
        if !candidate.is_file() {
            continue;
        }
        let mut command = Command::new(&candidate);
        command.arg("--keys");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        }
        match command.spawn() {
            Ok(_) => return Ok(()),
            Err(error) => {
                failure = Some(format!(
                    "Starting ShellWiz shortcuts from {}: {error}",
                    candidate.display()
                ));
            }
        }
    }
    Err(failure.unwrap_or_else(|| {
        format!(
            "Install ShellWiz or place {SHELL} next to KeyWiz to run shortcuts in the background."
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    /// The header's buttons stay apart at every width.
    #[test]
    fn header_buttons_stay_apart() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx, false);
        let mut app = Editor::new(None);
        let mut frame = eframe::Frame::_new_kittest();
        for width in (670..=1300).step_by(5) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width as f32, 540.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| eframe::App::ui(&mut app, ui, &mut frame));
            let buttons: Vec<egui::Rect> = ctx.viewport(|viewport| {
                let layers = viewport.prev_pass.widgets.layers();
                layers
                    .flat_map(|(_, widgets)| widgets)
                    .filter(|widget| {
                        widget.sense.senses_click()
                            && !widget.sense.senses_drag()
                            // The edges that resize the window are lower than any button.
                            && widget.rect.height() > 20.0
                            && widget.rect.bottom() < wiz_ui::header::HEIGHT
                    })
                    .map(|widget| widget.rect)
                    .collect()
            });
            assert!(buttons.len() >= 7, "{width}: {buttons:?}");
            for (index, a) in buttons.iter().enumerate() {
                for b in &buttons[index + 1..] {
                    let apart = !a.expand(0.9).intersects(b.expand(0.9));
                    assert!(apart, "{width}: {a:?} and {b:?}");
                }
            }
        }
    }
}
