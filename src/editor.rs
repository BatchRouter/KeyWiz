use std::io;
use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::null_mut;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use eframe::egui;
use wiz_ui::{Product, fonts};
fn colors() -> wiz_ui::Palette {
    wiz_ui::theme::current(Product::CoreWiz)
}
use windows_sys::Win32::System::StationsAndDesktops::{
    GetThreadDesktop, GetUserObjectInformationW, UOI_IO,
};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, GetCurrentThreadId};

use super::{Action, Settings, key_label, self_check, settings_directory, supported_keys};

pub fn run_editor(verify: bool) -> Result<(), String> {
    let (results, result) = mpsc::channel();
    if verify {
        require_inactive_desktop()?;
        self_check()?;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([740.0, 854.0])
            .with_min_inner_size([530.0, 480.0])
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

fn require_inactive_desktop() -> Result<(), String> {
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
            Err(error) => (Settings::default(), None, Some((error, true))),
        };
        Self {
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
            Ok(()) => {
                self.saved = Some(self.draft.clone());
                self.notice = Some(if self.draft.apply_when_closed {
                    match start_background_owner() {
                        Ok(()) => (
                            "Saved shortcuts. Starting the background shortcut service.".into(),
                            false,
                        ),
                        Err(error) => (format!("Shortcuts were saved. {error}"), true),
                    }
                } else {
                    ("Saved shortcuts.".into(), false)
                });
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
            ui.set_min_height(wiz_ui::CONTROL_HEIGHT);
            ui.label(action.label());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut key = current.map(|shortcut| shortcut.key);
                egui::ComboBox::from_id_salt("key")
                    .width(112.0)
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
                        .width(152.)
                        .selected_text(selected)
                        .show_ui(ui, |ui| {
                            for (value, label) in options {
                                ui.selectable_value(&mut modifiers, value, label);
                            }
                        });
                    (shortcut.alt, shortcut.shift) = modifiers;
                }
            });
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

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let verify = self.verification.is_some();
        if !verify {
            self.refresh_runtime_status();
        }
        let ctx = ui.ctx().clone();
        ui.painter().rect_filled(ui.max_rect(), 0, colors().bg);
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
                    ui.set_min_width(ui.available_width());
                    egui::Frame::new()
                        .fill(colors().panel)
                        .stroke(egui::Stroke::new(1.0_f32, colors().line))
                        .corner_radius(8)
                        .inner_margin(16)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (icon, _) = ui.allocate_exact_size(
                                    egui::vec2(48.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter();
                                let board = egui::Rect::from_center_size(
                                    icon.center(),
                                    egui::vec2(48.0, 32.0),
                                );
                                p.rect(
                                    board,
                                    6,
                                    colors().bg,
                                    egui::Stroke::new(1.5_f32, colors().accent),
                                    egui::StrokeKind::Inside,
                                );
                                for row in 0..2 {
                                    for column in 0..5 {
                                        p.rect_filled(
                                            egui::Rect::from_min_size(
                                                board.min
                                                    + egui::vec2(
                                                        6. + 8. * column as f32,
                                                        6. + 8. * row as f32,
                                                    ),
                                                egui::vec2(5., 5.),
                                            ),
                                            1,
                                            colors().accent,
                                        );
                                    }
                                }
                                p.rect_filled(
                                    egui::Rect::from_min_size(
                                        board.min + egui::vec2(12., 23.),
                                        egui::vec2(26., 5.),
                                    ),
                                    2,
                                    colors().accent,
                                );
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        fonts::weight(ui.ctx(), "KeyWiz", fonts::BRAND)
                                            .size(26.0)
                                            .color(colors().text),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Customize desktop and window shortcuts.",
                                        )
                                        .color(colors().muted),
                                    );
                                });
                            });
                        });
                    ui.add_space(12.0);
                    ui.scope(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            let dirty = self.saved.as_ref() != Some(&self.draft);
                            let valid = self.draft.validate().is_ok();
                            if ui
                                .add_enabled(
                                    dirty && valid,
                                    egui::Button::new(
                                        fonts::weight(ui.ctx(), "Save shortcuts", fonts::LABEL)
                                            .color(colors().ink),
                                    )
                                    .fill(colors().accent),
                                )
                                .clicked()
                                && !verify
                            {
                                self.save();
                            }
                            if ui.button("Reload").clicked() && !verify {
                                self.reload();
                            }
                            if ui.button("Restore defaults").clicked() {
                                self.draft = Settings::default();
                                self.notice = None;
                            }
                            if !verify
                                && self.draft.apply_when_closed
                                && ui
                                    .add_enabled(
                                        !dirty,
                                        egui::Button::new("Start background shortcuts"),
                                    )
                                    .clicked()
                            {
                                self.notice = Some(match start_background_owner() {
                                    Ok(()) => ("Starting background shortcuts.".into(), false),
                                    Err(error) => (error, true),
                                });
                            }
                        });
                        ui.add_space(4.0);
                        wiz_ui::switch(
                            ui,
                            &mut self.draft.apply_when_closed,
                            "Keep shortcuts available when ShellWiz is closed",
                        );
                    });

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
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let find = ui.input_mut(|input| {
                            input.consume_key(egui::Modifiers::CTRL, egui::Key::F)
                        });
                        let width = ui.available_width() - 70.;
                        let response = ui.add(
                            wiz_ui::text_edit(ui, &mut self.filter)
                                .desired_width(width)
                                .hint_text("Find an action or key combination  (Ctrl+F)"),
                        );
                        if find {
                            response.request_focus();
                        }
                        if ui
                            .add_enabled(!self.filter.is_empty(), egui::Button::new("Clear"))
                            .clicked()
                        {
                            self.filter.clear();
                            response.request_focus();
                        }
                    });
                    let mut group = None;
                    let mut show_window = false;
                    for action in Action::ALL {
                        show_window |= action == Action::SnapLayouts;
                        if !matches_filter(&self.draft, action, &self.filter) {
                            continue;
                        }
                        if group != Some(show_window) {
                            group = Some(show_window);
                            ui.add_space(4.);
                            ui.separator();
                            ui.add_space(4.0);
                            let heading = if !show_window {
                                "Shell shortcuts"
                            } else {
                                "Window shortcuts"
                            };
                            ui.label(
                                fonts::heading(ui.ctx(), heading)
                                    .color(colors().accent)
                                    .size(16.0),
                            );
                        }
                        ui.horizontal(|ui| self.edit_shortcut(ui, action));
                        if let Some(issue) = self.draft.issue(action) {
                            ui.colored_label(ui.visuals().error_fg_color, issue);
                        }
                    }
                    if group.is_none() {
                        ui.add_space(8.);
                        ui.label("No shortcuts match. Try an action name or press Clear.");
                    }
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(fonts::weight(ui.ctx(), "Registration status", fonts::LABEL));
                    if self.runtime.trim().is_empty() {
                        ui.weak("Status appears while ShellWiz owns shortcuts.");
                    } else {
                        ui.monospace(self.runtime.trim());
                    }
                });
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

fn start_background_owner() -> Result<(), String> {
    let beside = std::env::current_exe()
        .map_err(|error| format!("Finding ShellWiz: {error}"))?
        .with_file_name("shellwiz.exe");
    let installed = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("Programs").join("ShellWiz").join("shellwiz.exe"));
    let mut failure = None;
    for candidate in [Some(beside), installed].into_iter().flatten() {
        if !candidate.is_file() {
            continue;
        }
        match Command::new(&candidate)
            .arg("--keys")
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
        {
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
        "Install ShellWiz or place shellwiz.exe next to KeyWiz to run shortcuts in the background.".into()
    }))
}
