#![cfg_attr(windows, windows_subsystem = "windows")]

mod asav;
mod backup;
mod error;
mod hash;
mod scanner;
mod transfer;
mod update;

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use scanner::{Emulator, SaveEntry, SaveKind};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

enum BackgroundResult {
    Scan(Result<Vec<SaveEntry>, String>),
    Transfer(Result<PathBuf, String>),
    Restore(Result<PathBuf, String>),
    Detect {
        source: Vec<PathBuf>,
        destination: Vec<PathBuf>,
    },
    Update(Result<String, String>),
}

struct App {
    from: Emulator,
    to: Emulator,
    src: String,
    dst: String,
    entries: Vec<SaveEntry>,
    status: String,
    status_ok: bool,
    fonts_loaded: bool,
    logo_texture: Option<egui::TextureHandle>,
    show_manual: bool,
    show_autosave: bool,
    worker: Option<Receiver<BackgroundResult>>,
    busy: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            from: Emulator::Vodka,
            to: Emulator::Tequila,
            src: String::new(),
            dst: String::new(),
            entries: Vec::new(),
            status: "Ready. Detect both emulator paths to begin.".into(),
            status_ok: true,
            fonts_loaded: false,
            logo_texture: None,
            show_manual: true,
            show_autosave: true,
            worker: None,
            busy: false,
        }
    }
}

impl App {
    fn set_status(&mut self, message: impl Into<String>, ok: bool) {
        self.status = message.into();
        self.status_ok = ok;
    }

    fn detect_source(&mut self) {
        let paths = scanner::detect(self.from);
        match paths.as_slice() {
            [path] => {
                self.src = path.display().to_string();
                self.set_status("One source save folder detected.", true);
            }
            [] => {
                self.src.clear();
                self.set_status(
                    format!("No confirmed {} source folder was found.", self.from.name()),
                    false,
                );
            }
            _ => {
                self.src.clear();
                self.set_status(format!("{} source folders found. Choose the correct one manually; none was selected automatically.", paths.len()), false);
            }
        }
    }

    fn detect_destination(&mut self) {
        let paths = scanner::detect(self.to);
        match paths.as_slice() {
            [path] => {
                self.dst = path.display().to_string();
                self.set_status("One destination save folder detected.", true);
            }
            [] => {
                self.dst.clear();
                self.set_status(
                    format!(
                        "No confirmed {} destination folder was found.",
                        self.to.name()
                    ),
                    false,
                );
            }
            _ => {
                self.dst.clear();
                self.set_status(format!("{} destination folders found. Choose the correct one manually; none was selected automatically.", paths.len()), false);
            }
        }
    }

    fn detect_both(&mut self) {
        if self.busy {
            return;
        }
        let from = self.from;
        let to = self.to;
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let source = scanner::detect_all_drives(from);
            let destination = scanner::detect_all_drives(to);
            let _ = sender.send(BackgroundResult::Detect {
                source,
                destination,
            });
        });
        self.worker = Some(receiver);
        self.busy = true;
        self.set_status("Searching mounted drives…", true);
    }

    fn scan(&mut self) {
        if self.busy {
            return;
        }
        let root = PathBuf::from(self.src.trim());
        if self.src.trim().is_empty() {
            self.set_status("Choose a source save folder before scanning.", false);
            return;
        }
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = scanner::scan(&root).map_err(|error| error.to_string());
            let _ = sender.send(BackgroundResult::Scan(result));
        });
        self.worker = Some(receiver);
        self.busy = true;
        self.set_status("Scanning saves…", true);
    }

    fn transfer(&mut self) {
        if self.busy {
            return;
        }
        if self.from == self.to {
            self.set_status("Source and destination emulators must be different.", false);
            return;
        }
        if self.src.trim().is_empty() || self.dst.trim().is_empty() {
            self.set_status(
                "Choose both source and destination save folders first.",
                false,
            );
            return;
        }
        let selected = self.entries.iter().filter(|entry| entry.selected).count();
        if selected == 0 {
            self.set_status("Select at least one save before transferring.", false);
            return;
        }
        let entries = self.entries.clone();
        let source = PathBuf::from(self.src.trim());
        let destination = PathBuf::from(self.dst.trim());
        let emulator = self.to.name().to_string();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = transfer::transfer(&entries, &source, &destination, &emulator)
                .map_err(|error| error.to_string());
            let _ = sender.send(BackgroundResult::Transfer(result));
        });
        self.worker = Some(receiver);
        self.busy = true;
        self.set_status(
            format!("Preparing a verified backup and transferring {selected} save(s)…"),
            true,
        );
    }

    fn restore_backup(&mut self) {
        if self.busy {
            return;
        }
        if self.dst.trim().is_empty() {
            self.set_status(
                "Choose the destination save folder before restoring.",
                false,
            );
            return;
        }
        let Some(backup_dir) = rfd::FileDialog::new()
            .set_directory(backup::backups_dir())
            .pick_folder()
        else {
            return;
        };
        let confirmed = rfd::MessageDialog::new()
            .set_title("Confirm backup restore")
            .set_description("The selected backup will overwrite matching files in the destination. A safety backup of the current destination will be created first. Continue?")
            .set_buttons(rfd::MessageButtons::YesNo)
            .show() == rfd::MessageDialogResult::Yes;
        if !confirmed {
            return;
        }

        let destination = PathBuf::from(self.dst.trim());
        let expected_emulator = self.to.name().to_string();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = backup::restore(&destination, &backup_dir, &expected_emulator)
                .map_err(|error| error.to_string());
            let _ = sender.send(BackgroundResult::Restore(result));
        });
        self.worker = Some(receiver);
        self.busy = true;
        self.set_status("Verifying backup and preparing restore…", true);
    }

    fn check_update(&mut self) {
        if self.busy {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = update::check_and_download();
            let _ = sender.send(BackgroundResult::Update(result));
        });
        self.worker = Some(receiver);
        self.busy = true;
        self.set_status("Checking for updates…", true);
    }

    fn poll_worker(&mut self) {
        let poll = self.worker.as_ref().map(|receiver| receiver.try_recv());
        let result = match poll {
            Some(Ok(result)) => Some(result),
            Some(Err(TryRecvError::Empty)) | None => None,
            Some(Err(TryRecvError::Disconnected)) => {
                self.worker = None;
                self.busy = false;
                self.set_status("Background task stopped unexpectedly.", false);
                None
            }
        };
        let Some(result) = result else {
            return;
        };
        self.worker = None;
        self.busy = false;
        match result {
            BackgroundResult::Scan(Ok(entries)) => {
                self.set_status(
                    format!(
                        "Scan complete. {} structurally valid save(s) found.",
                        entries.len()
                    ),
                    true,
                );
                self.entries = entries;
            }
            BackgroundResult::Scan(Err(error)) => self.set_status(error, false),
            BackgroundResult::Transfer(Ok(backup_path)) => self.set_status(
                format!(
                    "Transfer complete. Destination backup saved at {}.",
                    backup_path.display()
                ),
                true,
            ),
            BackgroundResult::Transfer(Err(error)) => self.set_status(error, false),
            BackgroundResult::Restore(Ok(safety_backup)) => self.set_status(
                format!(
                    "Restore complete. The previous destination was backed up at {}.",
                    safety_backup.display()
                ),
                true,
            ),
            BackgroundResult::Restore(Err(error)) => self.set_status(error, false),
            BackgroundResult::Detect {
                source,
                destination,
            } => {
                if source.len() == 1 {
                    self.src = source[0].display().to_string();
                } else {
                    self.src.clear();
                }
                if destination.len() == 1 {
                    self.dst = destination[0].display().to_string();
                } else {
                    self.dst.clear();
                }
                self.set_status(format!(
                    "Drive search finished. Source: {} candidate(s); destination: {} candidate(s). Multiple matches require manual selection.",
                    source.len(), destination.len()
                ), !source.is_empty() && !destination.is_empty());
            }
            BackgroundResult::Update(Ok(message)) => {
                self.set_status(message, true);
                if update::was_update_started() {
                    std::process::exit(0);
                }
            }
            BackgroundResult::Update(Err(error)) => self.set_status(error, false),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll_worker();
        if self.busy {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if !self.fonts_loaded {
            load_windows_font(ctx);
            self.fonts_loaded = true;
        }
        if self.logo_texture.is_none() {
            if let Ok(image) = image::load_from_memory(include_bytes!(
                "../assets/gta6-save-transfer-reference.png"
            )) {
                let image = image.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                self.logo_texture = Some(ctx.load_texture(
                    "gta6-save-transfer-reference",
                    egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        apply_theme(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if let Some(texture) = &self.logo_texture {
                    ui.add(egui::Image::from_texture(texture).fit_to_exact_size(Vec2::splat(104.0)));
                }
                ui.add_space(14.0);
                ui.heading(RichText::new("GTA VI SAVE TRANSFER").strong().size(24.0));
                ui.add_space(12.0);
                ui.label(RichText::new("Offline • Safe • Byte-preserving").color(Color32::from_rgb(135, 150, 170)));
            });
            ui.label(RichText::new("Transfer story saves between compatible PC emulators").color(Color32::from_rgb(160, 170, 185)));
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TRANSFER SETUP").strong().color(Color32::from_rgb(120, 190, 255)));
                    ui.add_space(12.0);
                    ui.label("Choose the emulator to read from and the emulator to write to.");
                    if ui.button("Swap Source / Destination").clicked() {
                        std::mem::swap(&mut self.from, &mut self.to);
                        std::mem::swap(&mut self.src, &mut self.dst);
                    }
                    if ui.button("Detect Both Paths").clicked() { self.detect_both(); }
                    if self.busy { ui.spinner(); }
                    if ui
                        .add_sized(Vec2::new(145.0, 24.0), egui::Button::new("Check for Updates"))
                        .clicked()
                    {
                        self.check_update();
                    }
                });
            });
            ui.add_space(10.0);

            ui.group(|ui| {
                ui.label(RichText::new("SAVE LOCATIONS").strong().size(16.0).color(Color32::from_rgb(120, 190, 255)));
                ui.label(RichText::new("The source is read only. The destination is where the selected saves will be copied.").small().color(Color32::from_rgb(155, 165, 180)));
                ui.add_space(8.0);
                ui.columns(2, |columns| {
                    let source_clicked = path_card(&mut columns[0], "1. READ FROM", "SOURCE SAVE FOLDER", &mut self.from, &mut self.src, true);
                    let destination_clicked = path_card(&mut columns[1], "2. WRITE TO", "DESTINATION SAVE FOLDER", &mut self.to, &mut self.dst, true);
                    if source_clicked { self.detect_source(); }
                    if destination_clicked { self.detect_destination(); }
                });
            });
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui.add_enabled(!self.busy, egui::Button::new("Scan Saves")).clicked() { self.scan(); }
                if ui.add_enabled(!self.busy, egui::Button::new("Select All")).clicked() { for entry in &mut self.entries { entry.selected = true; } }
                if ui.add_enabled(!self.busy, egui::Button::new("Clear Selection")).clicked() { for entry in &mut self.entries { entry.selected = false; } }
                if ui.add_enabled(!self.busy, egui::Button::new("Transfer Selected")).clicked() { self.transfer(); }
                if ui.add_enabled(!self.busy, egui::Button::new("Restore Backup…")).clicked() { self.restore_backup(); }
            });
            ui.add_space(8.0);

            let selected = self.entries.iter().filter(|e| e.selected).count();
            let manual = self.entries.iter().filter(|e| e.kind == SaveKind::Manual).count();
            let autosave = self.entries.iter().filter(|e| e.kind == SaveKind::Autosave).count();
            ui.horizontal(|ui| {
                stat_card(ui, "DISCOVERED", self.entries.len().to_string(), Color32::from_rgb(100, 170, 235));
                stat_card(ui, "SELECTED", selected.to_string(), Color32::from_rgb(115, 205, 165));
                stat_card(ui, "MANUAL", manual.to_string(), Color32::from_rgb(190, 170, 245));
                stat_card(ui, "AUTOSAVE", autosave.to_string(), Color32::from_rgb(245, 185, 105));
            });
            ui.add_space(8.0);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("SAVE PREVIEW").strong().color(Color32::from_rgb(120, 190, 255)));
                    ui.add_space(15.0);
                    ui.checkbox(&mut self.show_manual, "Manual saves");
                    ui.checkbox(&mut self.show_autosave, "Autosave");
                });
                ui.separator();
                egui::ScrollArea::both().max_height(330.0).show(ui, |ui| {
                    egui::Grid::new("save_table").striped(true).min_col_width(65.0).show(ui, |ui| {
                        for header in ["Copy", "Slot", "Type", "Title", "Progress", "Version", "Size", "Modified", "Status"] { ui.label(RichText::new(header).strong()); }
                        ui.end_row();
                        for entry in &mut self.entries {
                            if (entry.kind == SaveKind::Manual && !self.show_manual) || (entry.kind == SaveKind::Autosave && !self.show_autosave) { continue; }
                            ui.checkbox(&mut entry.selected, "");
                            ui.label(&entry.name);
                            ui.label(RichText::new(entry.kind.label()).color(if entry.kind == SaveKind::Autosave { Color32::from_rgb(245, 185, 105) } else { Color32::from_rgb(190, 170, 245) }));
                            ui.label(&entry.info.title);
                            ui.label(entry.info.progress.map(|p| format!("{p}%")).unwrap_or_else(|| "Unknown".into()));
                            ui.label(&entry.version);
                            ui.label(format!("{} KB", entry.data.len() / 1024));
                            ui.label(&entry.modified);
                            let status = ui.label(if entry.warnings.is_empty() {
                                RichText::new("STRUCTURE OK").color(Color32::from_rgb(115, 205, 165))
                            } else {
                                RichText::new("OLDER FALLBACK").color(Color32::from_rgb(245, 185, 105))
                            });
                            if !entry.warnings.is_empty() {
                                status.on_hover_text(entry.warnings.join("\n"));
                            }
                            ui.end_row();
                        }
                    });
                });
            });
            ui.add_space(8.0);
            let color = if self.status_ok { Color32::from_rgb(115, 205, 165) } else { Color32::from_rgb(245, 125, 125) };
            ui.label(RichText::new(format!("STATUS  •  {}", self.status)).color(color));
            if self.busy {
                ui.label(RichText::new("A background task is running. The window remains responsive; wait for the status to update.").small().color(Color32::from_rgb(135, 190, 230)));
            }
            ui.add_space(5.0);
            ui.label(RichText::new("Transfers create a verified destination backup first. Restore Backup verifies SHA-256 and creates a safety backup before overwriting matching files.").small().color(Color32::from_rgb(145, 155, 170)));
        });
    }
}

fn path_card(
    ui: &mut egui::Ui,
    label: &str,
    subtitle: &str,
    emulator: &mut Emulator,
    value: &mut String,
    _show_choose: bool,
) -> bool {
    let mut clicked = false;
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(30, 35, 43))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(65, 78, 95)))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(label)
                    .strong()
                    .size(15.0)
                    .color(Color32::from_rgb(120, 205, 255)),
            );
            ui.label(
                RichText::new(subtitle)
                    .small()
                    .color(Color32::from_rgb(170, 180, 195)),
            );
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.label("Emulator:");
                egui::ComboBox::from_id_salt(format!("{label}-emulator"))
                    .selected_text(emulator.name())
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for choice in all_emulators() {
                            ui.selectable_value(emulator, choice, choice.name());
                        }
                    });
            });
            ui.add_space(5.0);
            ui.label(
                RichText::new("Folder path")
                    .small()
                    .color(Color32::from_rgb(170, 180, 195)),
            );
            ui.add(
                egui::TextEdit::singleline(value)
                    .desired_width(f32::INFINITY)
                    .hint_text("Select or detect a save folder"),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_sized(Vec2::new(125.0, 28.0), egui::Button::new("Detect Path"))
                    .clicked()
                {
                    clicked = true;
                }
                if ui
                    .add_sized(Vec2::new(95.0, 28.0), egui::Button::new("Choose…"))
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        *value = path.display().to_string();
                    }
                }
            });
        });
    clicked
}

fn all_emulators() -> [Emulator; 32] {
    [
        Emulator::Vodka,
        Emulator::Tequila,
        Emulator::Victory,
        Emulator::Mandy,
        Emulator::VodkaContinued,
        Emulator::LarpCity,
        Emulator::MiniXs,
        Emulator::LarpAmd,
        Emulator::VictoryBogdy,
        Emulator::JustCity,
        Emulator::VictoryXmem,
        Emulator::Darner,
        Emulator::ReVictory,
        Emulator::ReVictoryRdna3,
        Emulator::KestrelNext,
        Emulator::VictoryRx580,
        Emulator::Leila,
        Emulator::ReVive,
        Emulator::VodkaRdna,
        Emulator::DarlingLucia,
        Emulator::Gimmzy,
        Emulator::Kelvaroq,
        Emulator::Yotikz,
        Emulator::Clancy,
        Emulator::LarpMoreBetter,
        Emulator::Palmline,
        Emulator::Suspect,
        Emulator::Coroq,
        Emulator::Vcrr,
        Emulator::CnfLarpCommunity,
        Emulator::CnfLarpAmd,
        Emulator::CnfLarp,
    ]
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: String, color: Color32) {
    ui.group(|ui| {
        ui.set_min_width(120.0);
        ui.label(
            RichText::new(label)
                .small()
                .color(Color32::from_rgb(150, 160, 175)),
        );
        ui.label(RichText::new(value).size(20.0).strong().color(color));
    });
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    // Reference-inspired palette: midnight violet, restrained magenta, electric blue, sunset orange.
    visuals.window_fill = Color32::from_rgb(12, 13, 35);
    visuals.panel_fill = Color32::from_rgb(15, 16, 43);
    visuals.extreme_bg_color = Color32::from_rgb(7, 8, 24);
    visuals.faint_bg_color = Color32::from_rgb(28, 19, 57);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(27, 23, 58);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(44, 27, 78);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(64, 34, 94);
    visuals.widgets.active.bg_fill = Color32::from_rgb(112, 44, 145);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(76, 58, 122));
    visuals.selection.bg_fill = Color32::from_rgb(48, 93, 177);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(255, 142, 194));
    visuals.override_text_color = Some(Color32::from_rgb(246, 239, 255));
    ctx.set_visuals(visuals);
}

fn load_windows_font(ctx: &egui::Context) {
    #[cfg(not(target_os = "windows"))]
    let _ = ctx;
    #[cfg(target_os = "windows")]
    {
        for path in [
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\tahoma.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                let mut fonts = egui::FontDefinitions::default();
                fonts.font_data.insert(
                    "windows_unicode".into(),
                    egui::FontData::from_owned(bytes).into(),
                );
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    fonts
                        .families
                        .entry(family)
                        .or_default()
                        .insert(0, "windows_unicode".into());
                }
                ctx.set_fonts(fonts);
                break;
            }
        }
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--apply-update") {
        let _ = update::apply_from_args(&args);
        return Ok(());
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("GTA VI SAVE TRANSFER")
        .with_inner_size([1200.0, 760.0])
        .with_min_inner_size([900.0, 620.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!(
        "../assets/gta6-save-transfer-reference.png"
    )) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "GTA VI SAVE TRANSFER",
        options,
        Box::new(|_| Ok(Box::new(App::default()))),
    )
}
