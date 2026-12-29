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
                    if ui.button("Scan All Drives").clicked() { self.detect_both(); }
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
                if ui.add_sized(Vec2::new(120.0, 30.0), egui::Button::new("Scan Saves")).clicked() { self.scan(); }
                if ui.button("Select All").clicked() { for entry in &mut self.entries { entry.selected = true; } }
                if ui.button("Clear Selection").clicked() { for entry in &mut self.entries { entry.selected = false; } }
                if ui.add_sized(Vec2::new(145.0, 30.0), egui::Button::new("Transfer Selected")).clicked() { self.transfer(); }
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
                            ui.label(RichText::new("VALID").color(Color32::from_rgb(115, 205, 165)));
                            ui.end_row();
                        }
                    });
                });
            });
            ui.add_space(8.0);
            let color = if self.status_ok { Color32::from_rgb(115, 205, 165) } else { Color32::from_rgb(245, 125, 125) };
            ui.label(RichText::new(format!("STATUS  •  {}", self.status)).color(color));
            ui.add_space(5.0);
            ui.label(RichText::new("Backups are created automatically before every transfer. The source is never deleted.").small().color(Color32::from_rgb(145, 155, 170)));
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
