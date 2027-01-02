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

struct App {
    from: Emulator,
    to: Emulator,
    src: String,
    dst: String,
    entries: Vec<SaveEntry>,
    status: String,
    status_ok: bool,
    transfer_status: String,
    transfer_status_ok: bool,
    update_status: String,
    update_status_ok: bool,
    fonts_loaded: bool,
    logo_texture: Option<egui::TextureHandle>,
    show_manual: bool,
    show_autosave: bool,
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
            transfer_status: "No transfer has been performed yet.".into(),
            transfer_status_ok: true,
            update_status: format!(
                "Current version: v{} — Update check not run yet.",
                update::CURRENT_VERSION
            ),
            update_status_ok: true,
            fonts_loaded: false,
            logo_texture: None,
            show_manual: true,
            show_autosave: true,
        }
    }
}

impl App {
    fn set_status(&mut self, message: impl Into<String>, ok: bool) {
        self.status = message.into();
        self.status_ok = ok;
    }

    fn set_transfer_status(&mut self, message: impl Into<String>, ok: bool) {
        self.transfer_status = message.into();
        self.transfer_status_ok = ok;
    }

    fn set_update_status(&mut self, message: impl Into<String>, ok: bool) {
        self.update_status = message.into();
        self.update_status_ok = ok;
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
            self.set_transfer_status(
                "Transfer failed: source and destination must be different.",
                false,
            );
            self.set_status("Source and destination emulators must be different.", false);
            return;
        }
        let selected = self.entries.iter().filter(|e| e.selected).count();
        if selected == 0 {
            self.set_transfer_status("Transfer failed: select at least one save first.", false);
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
        if self.status_ok {
            self.set_transfer_status(
                format!(
                    "Transfer successful: {} save(s) copied after destination backup.",
                    selected
                ),
                true,
            );
        } else {
            self.set_transfer_status(format!("Transfer failed: {}", self.status), false);
        }
    }

    fn check_update(&mut self) {
        self.set_update_status(
            format!(
                "Current version: v{} — Checking for updates...",
                update::CURRENT_VERSION
            ),
            true,
        );
        self.set_status("Checking for updates...", true);
        match update::check_and_download() {
            Ok(message) => {
                self.set_update_status(
                    format!(
                        "Current version: v{} — {}",
                        update::CURRENT_VERSION,
                        message
                    ),
                    true,
                );
                self.set_status(message, true);
                if update::was_update_started() {
                    std::process::exit(0);
                }
            }
            Err(error) => {
                self.set_update_status(
                    format!("Current version: v{} — {}", update::CURRENT_VERSION, error),
                    false,
                );
                self.set_status(error, false);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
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
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if let Some(texture) = &self.logo_texture {
                    ui.add(egui::Image::from_texture(texture).fit_to_exact_size(Vec2::splat(72.0)));
                    ui.add_space(12.0);
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new("GTA VI SAVE TRANSFER").size(25.0).strong().color(Color32::from_rgb(248, 242, 255)));
                    ui.label(RichText::new("Portable save manager  /  Windows x64").size(13.0).color(Color32::from_rgb(166, 173, 198)));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized(Vec2::new(150.0, 34.0), egui::Button::new(RichText::new("Check for updates").size(13.0))).clicked() {
                        self.check_update();
                    }
                });
            });
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(12.0);

            egui::ScrollArea::vertical()
                .id_salt("main-content-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::group(ui.style()).inner_margin(14.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TRANSFER WORKSPACE").size(12.0).strong().color(Color32::from_rgb(255, 143, 196)));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Choose a source, choose a destination, then review before copying.").small().color(Color32::from_rgb(164, 174, 196)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Swap source / destination").clicked() {
                            std::mem::swap(&mut self.from, &mut self.to);
                            std::mem::swap(&mut self.src, &mut self.dst);
                        }
                        if ui.button("Scan all drives").clicked() { self.detect_both(); }
                    });
                });
                ui.add_space(12.0);
                ui.columns(2, |columns| {
                    let source_clicked = path_card(&mut columns[0], "01", "READ FROM", "Source save folder", &mut self.from, &mut self.src);
                    let destination_clicked = path_card(&mut columns[1], "02", "WRITE TO", "Destination save folder", &mut self.to, &mut self.dst);
                    if source_clicked { self.detect_source(); }
                    if destination_clicked { self.detect_destination(); }
                });
                    });
                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        if ui.add_sized(Vec2::new(142.0, 36.0), egui::Button::new(RichText::new("Scan saves").strong())).clicked() { self.scan(); }
                        if ui.button("Select all").clicked() { for entry in &mut self.entries { entry.selected = true; } }
                        if ui.button("Clear selection").clicked() { for entry in &mut self.entries { entry.selected = false; } }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized(Vec2::new(174.0, 36.0), egui::Button::new(RichText::new("Transfer selected").strong().color(Color32::from_rgb(255, 242, 255)))).clicked() { self.transfer(); }
                        });
                    });
                    ui.add_space(12.0);

                    status_strip(ui, "TRANSFER STATUS", &self.transfer_status, self.transfer_status_ok);
                    ui.add_space(12.0);

                    let selected = self.entries.iter().filter(|e| e.selected).count();
                    let manual = self.entries.iter().filter(|e| e.kind == SaveKind::Manual).count();
                    let autosave = self.entries.iter().filter(|e| e.kind == SaveKind::Autosave).count();
                    ui.horizontal(|ui| {
                        stat_card(ui, "DISCOVERED", self.entries.len().to_string(), Color32::from_rgb(105, 187, 255));
                        stat_card(ui, "SELECTED", selected.to_string(), Color32::from_rgb(103, 220, 168));
                        stat_card(ui, "MANUAL", manual.to_string(), Color32::from_rgb(203, 163, 255));
                        stat_card(ui, "AUTOSAVE", autosave.to_string(), Color32::from_rgb(255, 190, 105));
                    });
                    ui.add_space(12.0);

                    egui::Frame::group(ui.style()).inner_margin(12.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("SAVE LIBRARY").size(12.0).strong().color(Color32::from_rgb(105, 187, 255)));
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("{} item(s) detected", self.entries.len())).small().color(Color32::from_rgb(151, 162, 187)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.checkbox(&mut self.show_autosave, "Autosave");
                                ui.checkbox(&mut self.show_manual, "Manual saves");
                            });
                        });
                        ui.add_space(8.0);
                        egui::ScrollArea::horizontal().auto_shrink([false, true]).show(ui, |ui| {
                            egui::Grid::new("save_table").striped(true).min_col_width(62.0).spacing([14.0, 8.0]).show(ui, |ui| {
                                for header in ["Copy", "Slot", "Type", "Title", "Progress", "Version", "Size", "Modified", "Status"] {
                                    ui.label(RichText::new(header).size(12.0).strong().color(Color32::from_rgb(169, 180, 205)));
                                }
                                ui.end_row();
                                for entry in &mut self.entries {
                                    if (entry.kind == SaveKind::Manual && !self.show_manual) || (entry.kind == SaveKind::Autosave && !self.show_autosave) { continue; }
                                    ui.checkbox(&mut entry.selected, "");
                                    ui.label(RichText::new(&entry.name).color(Color32::from_rgb(237, 231, 247)));
                                    ui.label(RichText::new(entry.kind.label()).color(if entry.kind == SaveKind::Autosave { Color32::from_rgb(255, 190, 105) } else { Color32::from_rgb(203, 163, 255) }));
                                    ui.label(&entry.info.title);
                                    ui.label(entry.info.progress.map(|p| format!("{p}%")).unwrap_or_else(|| "Unknown".into()));
                                    ui.label(&entry.version);
                                    ui.label(format!("{} KB", entry.data.len() / 1024));
                                    ui.label(&entry.modified);
                                    ui.label(RichText::new("VALID").size(12.0).color(Color32::from_rgb(103, 220, 168)));
                                    ui.end_row();
                                }
                            });
                        });
                    });
                    ui.add_space(10.0);
                    let status_color = if self.status_ok { Color32::from_rgb(103, 220, 168) } else { Color32::from_rgb(255, 126, 145) };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("STATUS").strong().color(status_color));
                        ui.label(RichText::new(&self.status).color(status_color));
                    });
                    ui.label(RichText::new("Destination backup is created automatically. The source folder is never edited or deleted.").small().color(Color32::from_rgb(137, 148, 174)));
                    ui.add_space(14.0);
                    status_strip(ui, "UPDATE STATUS", &self.update_status, self.update_status_ok);
                });
        });
    }
}

fn path_card(
    ui: &mut egui::Ui,
    number: &str,
    label: &str,
    subtitle: &str,
    emulator: &mut Emulator,
    value: &mut String,
) -> bool {
    let mut clicked = false;
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(24, 24, 55))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(68, 67, 112)))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(number)
                        .size(20.0)
                        .strong()
                        .color(Color32::from_rgb(255, 143, 196)),
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(label)
                            .size(14.0)
                            .strong()
                            .color(Color32::from_rgb(231, 226, 247)),
                    );
                    ui.label(
                        RichText::new(subtitle)
                            .small()
                            .color(Color32::from_rgb(150, 162, 188)),
                    );
                });
            });
            ui.add_space(9.0);
            ui.label(
                RichText::new("Runner")
                    .small()
                    .color(Color32::from_rgb(157, 168, 193)),
            );
            egui::ComboBox::from_id_salt(format!("{number}-{label}-runner"))
                .selected_text(emulator.name())
                .width(ui.available_width() - 4.0)
                .show_ui(ui, |ui| {
                    for choice in all_emulators() {
                        ui.selectable_value(emulator, choice, choice.name());
                    }
                });
            ui.add_space(7.0);
            ui.label(
                RichText::new("Folder path")
                    .small()
                    .color(Color32::from_rgb(157, 168, 193)),
            );
            ui.add(
                egui::TextEdit::singleline(value)
                    .desired_width(f32::INFINITY)
                    .hint_text("Detect or choose a save folder"),
            );
            ui.add_space(7.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_sized(Vec2::new(126.0, 29.0), egui::Button::new("Detect path"))
                    .clicked()
                {
                    clicked = true;
                }
                if ui
                    .add_sized(Vec2::new(100.0, 29.0), egui::Button::new("Choose folder"))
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

fn all_emulators() -> [Emulator; 35] {
    [
        Emulator::Vodka,
        Emulator::Tequila,
        Emulator::Victory,
        Emulator::Mandy,
        Emulator::VodkaContinued,
        Emulator::VodkaRdna,
        Emulator::VictoryBogdy,
        Emulator::VictoryXmem,
        Emulator::VictoryRx580,
        Emulator::ReVictory,
        Emulator::ReVictoryRdna3,
        Emulator::ReVive,
        Emulator::JustCity,
        Emulator::Darner,
        Emulator::KestrelNext,
        Emulator::Leila,
        Emulator::DarlingLucia,
        Emulator::Gimmzy,
        Emulator::Kelvaroq,
        Emulator::Yotikz,
        Emulator::Clancy,
        Emulator::LarpMoreBetter,
        Emulator::LarpCity,
        Emulator::LarpAmd,
        Emulator::MiniXs,
        Emulator::Palmline,
        Emulator::Suspect,
        Emulator::Coroq,
        Emulator::Vcrr,
        Emulator::CnfLarpCommunity,
        Emulator::CnfLarpAmd,
        Emulator::CnfLarp,
        Emulator::Shadder,
        Emulator::KytyPs5,
        Emulator::WingVIn,
    ]
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: String, color: Color32) {
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(24, 24, 55))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(54, 55, 91)))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_min_width(136.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(label)
                        .size(10.0)
                        .strong()
                        .color(Color32::from_rgb(147, 158, 184)),
                );
                ui.label(RichText::new(value).size(20.0).strong().color(color));
            });
        });
}

fn status_strip(ui: &mut egui::Ui, label: &str, message: &str, ok: bool) {
    let accent = if ok {
        Color32::from_rgb(103, 220, 168)
    } else {
        Color32::from_rgb(255, 126, 145)
    };
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(22, 23, 49))
        .stroke(Stroke::new(1.0_f32, accent.gamma_multiply(0.55)))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(11.0).strong().color(accent));
                ui.separator();
                ui.label(
                    RichText::new(message)
                        .size(12.0)
                        .color(Color32::from_rgb(220, 221, 235)),
                );
            });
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
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.visuals = visuals;
    ctx.set_style(style);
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
