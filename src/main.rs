#![cfg_attr(windows, windows_subsystem = "windows")]

mod asav;
mod backup;
mod error;
mod hash;
mod i18n;
mod scanner;
mod transfer;
mod update;

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use i18n::{Language, text};
use scanner::{Emulator, SaveEntry, SaveKind};

struct App {
    from: Emulator,
    to: Emulator,
    src: String,
    dst: String,
    entries: Vec<SaveEntry>,
    status: String,
    status_ok: bool,
    fonts_loaded: bool,
    show_manual: bool,
    show_autosave: bool,
    language: Language,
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
            show_manual: true,
            show_autosave: true,
            language: Language::English,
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
        if let Some(path) = paths.first() {
            self.src = path.display().to_string();
            self.set_status(format!("Detected {} source path(s).", paths.len()), true);
        } else {
            self.set_status(
                format!("No confirmed {} source folder was found.", self.from.name()),
                false,
            );
        }
    }

    fn detect_destination(&mut self) {
        let paths = scanner::detect(self.to);
        if let Some(path) = paths.first() {
            self.dst = path.display().to_string();
            self.set_status(
                format!("Detected {} destination path(s).", paths.len()),
                true,
            );
        } else {
            self.set_status(
                format!(
                    "No confirmed {} destination folder was found.",
                    self.to.name()
                ),
                false,
            );
        }
    }

    fn detect_both(&mut self) {
        let source = scanner::detect_all_drives(self.from);
        let destination = scanner::detect_all_drives(self.to);
        if let Some(path) = source.first() {
            self.src = path.display().to_string();
        }
        if let Some(path) = destination.first() {
            self.dst = path.display().to_string();
        }
        self.set_status(
            format!(
                "All drives scanned. Source: {} path(s) | destination: {} path(s).",
                source.len(),
                destination.len()
            ),
            !source.is_empty() && !destination.is_empty(),
        );
    }

    fn scan(&mut self) {
        match scanner::scan(std::path::Path::new(&self.src)) {
            Ok(entries) => {
                self.set_status(
                    format!("Scan complete. {} valid save(s) found.", entries.len()),
                    true,
                );
                self.entries = entries;
            }
            Err(error) => self.set_status(error.to_string(), false),
        }
    }

    fn transfer(&mut self) {
        if self.from == self.to {
            self.set_status("Source and destination emulators must be different.", false);
            return;
        }
        let selected = self.entries.iter().filter(|e| e.selected).count();
        if selected == 0 {
            self.set_status("Select at least one save before transferring.", false);
            return;
        }
        match transfer::transfer(
            &self.entries,
            std::path::Path::new(&self.dst),
            self.to.name(),
        ) {
            Ok(_) => self.set_status(
                format!(
                    "Transfer complete. {} save(s) copied after backup.",
                    selected
                ),
                true,
            ),
            Err(error) => self.set_status(error.to_string(), false),
        }
    }

    fn check_update(&mut self) {
        self.set_status("Checking for updates...", true);
        match update::check_and_download() {
            Ok(message) => {
                self.set_status(message, true);
                if update::was_update_started() {
                    std::process::exit(0);
                }
            }
            Err(error) => self.set_status(error, false),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.fonts_loaded {
            load_windows_font(ctx);
            self.fonts_loaded = true;
        }
        apply_theme(ctx);
        let layout = if self.language == Language::Arabic {
            egui::Layout::right_to_left(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Min)
        };
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(layout, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("GTA VI SAVE TRANSFER").strong().size(24.0));
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(text(self.language, "tagline"))
                            .color(Color32::from_rgb(135, 150, 170)),
                    );
                });
                ui.label(
                    RichText::new(text(self.language, "subtitle"))
                        .color(Color32::from_rgb(160, 170, 185)),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(text(self.language, "language"));
                    egui::ComboBox::from_id_salt("language_selector")
                        .selected_text(self.language.name())
                        .width(125.0)
                        .show_ui(ui, |ui| {
                            for language in Language::ALL {
                                ui.selectable_value(&mut self.language, language, language.name());
                            }
                        });
                });

                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(text(self.language, "setup"))
                                .strong()
                                .color(Color32::from_rgb(120, 190, 255)),
                        );
                        ui.add_space(12.0);
                        ui.label(text(self.language, "choose_emulators"));
                        if ui.button(text(self.language, "swap")).clicked() {
                            std::mem::swap(&mut self.from, &mut self.to);
                            std::mem::swap(&mut self.src, &mut self.dst);
                        }
                        if ui.button(text(self.language, "detect_both")).clicked() {
                            self.detect_both();
                        }
                        if ui.button(text(self.language, "scan_drives")).clicked() {
                            self.detect_both();
                        }
                        if ui
                            .add_sized(
                                Vec2::new(145.0, 24.0),
                                egui::Button::new(text(self.language, "updates")),
                            )
                            .clicked()
                        {
                            self.check_update();
                        }
                    });
                });
                ui.add_space(10.0);

                ui.group(|ui| {
                    ui.label(
                        RichText::new(text(self.language, "locations"))
                            .strong()
                            .size(16.0)
                            .color(Color32::from_rgb(120, 190, 255)),
                    );
                    ui.label(
                        RichText::new(text(self.language, "readonly"))
                            .small()
                            .color(Color32::from_rgb(155, 165, 180)),
                    );
                    ui.add_space(8.0);
                    ui.columns(2, |columns| {
                        let source_clicked = path_card(
                            &mut columns[0],
                            text(self.language, "read_from"),
                            text(self.language, "source_folder"),
                            &mut self.from,
                            &mut self.src,
                            self.language,
                            true,
                        );
                        let destination_clicked = path_card(
                            &mut columns[1],
                            text(self.language, "write_to"),
                            text(self.language, "destination_folder"),
                            &mut self.to,
                            &mut self.dst,
                            self.language,
                            true,
                        );
                        if source_clicked {
                            self.detect_source();
                        }
                        if destination_clicked {
                            self.detect_destination();
                        }
                    });
                });
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            Vec2::new(120.0, 30.0),
                            egui::Button::new(text(self.language, "scan")),
                        )
                        .clicked()
                    {
                        self.scan();
                    }
                    if ui.button(text(self.language, "select_all")).clicked() {
                        for entry in &mut self.entries {
                            entry.selected = true;
                        }
                    }
                    if ui.button(text(self.language, "clear")).clicked() {
                        for entry in &mut self.entries {
                            entry.selected = false;
                        }
                    }
                    if ui
                        .add_sized(
                            Vec2::new(145.0, 30.0),
                            egui::Button::new(text(self.language, "transfer")),
                        )
                        .clicked()
                    {
                        self.transfer();
                    }
                });
                ui.add_space(8.0);

                let selected = self.entries.iter().filter(|e| e.selected).count();
                let manual = self
                    .entries
                    .iter()
                    .filter(|e| e.kind == SaveKind::Manual)
                    .count();
                let autosave = self
                    .entries
                    .iter()
                    .filter(|e| e.kind == SaveKind::Autosave)
                    .count();
                ui.horizontal(|ui| {
                    stat_card(
                        ui,
                        text(self.language, "discovered"),
                        self.entries.len().to_string(),
                        Color32::from_rgb(100, 170, 235),
                    );
                    stat_card(
                        ui,
                        text(self.language, "selected"),
                        selected.to_string(),
                        Color32::from_rgb(115, 205, 165),
                    );
                    stat_card(
                        ui,
                        text(self.language, "manual"),
                        manual.to_string(),
                        Color32::from_rgb(190, 170, 245),
                    );
                    stat_card(
                        ui,
                        text(self.language, "autosave"),
                        autosave.to_string(),
                        Color32::from_rgb(245, 185, 105),
                    );
                });
                ui.add_space(8.0);

                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(text(self.language, "preview"))
                                .strong()
                                .color(Color32::from_rgb(120, 190, 255)),
                        );
                        ui.add_space(15.0);
                        ui.checkbox(&mut self.show_manual, text(self.language, "manual"));
                        ui.checkbox(&mut self.show_autosave, text(self.language, "autosave"));
                    });
                    ui.separator();
                    egui::ScrollArea::both().max_height(330.0).show(ui, |ui| {
                        egui::Grid::new("save_table")
                            .striped(true)
                            .min_col_width(65.0)
                            .show(ui, |ui| {
                                for key in [
                                    "copy", "slot", "type", "title", "progress", "version", "size",
                                    "modified", "status",
                                ] {
                                    ui.label(RichText::new(text(self.language, key)).strong());
                                }
                                ui.end_row();
                                for entry in &mut self.entries {
                                    if (entry.kind == SaveKind::Manual && !self.show_manual)
                                        || (entry.kind == SaveKind::Autosave && !self.show_autosave)
                                    {
                                        continue;
                                    }
                                    ui.checkbox(&mut entry.selected, "");
                                    ui.label(&entry.name);
                                    ui.label(RichText::new(entry.kind.label()).color(
                                        if entry.kind == SaveKind::Autosave {
                                            Color32::from_rgb(245, 185, 105)
                                        } else {
                                            Color32::from_rgb(190, 170, 245)
                                        },
                                    ));
                                    ui.label(&entry.info.title);
                                    ui.label(
                                        entry
                                            .info
                                            .progress
                                            .map(|p| format!("{p}%"))
                                            .unwrap_or_else(|| "Unknown".into()),
                                    );
                                    ui.label(&entry.version);
                                    ui.label(format!("{} KB", entry.data.len() / 1024));
                                    ui.label(&entry.modified);
                                    ui.label(
                                        RichText::new(text(self.language, "valid"))
                                            .color(Color32::from_rgb(115, 205, 165)),
                                    );
                                    ui.end_row();
                                }
                            });
                    });
                });
                ui.add_space(8.0);
                let color = if self.status_ok {
                    Color32::from_rgb(115, 205, 165)
                } else {
                    Color32::from_rgb(245, 125, 125)
                };
                ui.label(RichText::new(format!("STATUS  •  {}", self.status)).color(color));
                ui.add_space(5.0);
                ui.label(
                    RichText::new(text(self.language, "backup_note"))
                        .small()
                        .color(Color32::from_rgb(145, 155, 170)),
                );
            });
        });
    }
}

fn path_card(
    ui: &mut egui::Ui,
    label: &str,
    subtitle: &str,
    emulator: &mut Emulator,
    value: &mut String,
    language: Language,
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
                ui.label(text(language, "emulator"));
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
                RichText::new(text(language, "folder_path"))
                    .small()
                    .color(Color32::from_rgb(170, 180, 195)),
            );
            ui.add(
                egui::TextEdit::singleline(value)
                    .desired_width(f32::INFINITY)
                    .hint_text(text(language, "folder_path")),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_sized(
                        Vec2::new(125.0, 28.0),
                        egui::Button::new(text(language, "detect_path")),
                    )
                    .clicked()
                {
                    clicked = true;
                }
                if ui
                    .add_sized(
                        Vec2::new(95.0, 28.0),
                        egui::Button::new(text(language, "choose")),
                    )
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
    // Neon Vice City palette: deep midnight blue, hot pink, cyan and sunset orange.
    visuals.window_fill = Color32::from_rgb(12, 17, 32);
    visuals.panel_fill = Color32::from_rgb(12, 17, 32);
    visuals.extreme_bg_color = Color32::from_rgb(7, 11, 22);
    visuals.faint_bg_color = Color32::from_rgb(20, 26, 46);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 32, 52);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(35, 46, 70);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(45, 70, 94);
    visuals.widgets.active.bg_fill = Color32::from_rgb(48, 142, 168);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(70, 94, 116));
    visuals.selection.bg_fill = Color32::from_rgb(38, 125, 150);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(238, 166, 101));
    visuals.override_text_color = Some(Color32::from_rgb(235, 241, 246));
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("GTA VI SAVE TRANSFER")
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([900.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "GTA VI SAVE TRANSFER",
        options,
        Box::new(|_| Ok(Box::new(App::default()))),
    )
}
