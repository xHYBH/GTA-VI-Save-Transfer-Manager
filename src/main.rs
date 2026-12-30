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

const BG: Color32 = Color32::from_rgb(15, 16, 23);
const PANEL: Color32 = Color32::from_rgb(25, 27, 37);
const PANEL_ALT: Color32 = Color32::from_rgb(31, 33, 44);
const BORDER: Color32 = Color32::from_rgb(52, 55, 69);
const TEXT: Color32 = Color32::from_rgb(238, 237, 243);
const MUTED: Color32 = Color32::from_rgb(151, 154, 169);
const PINK: Color32 = Color32::from_rgb(224, 119, 178);
const CYAN: Color32 = Color32::from_rgb(113, 190, 207);
const GREEN: Color32 = Color32::from_rgb(111, 197, 158);
const AMBER: Color32 = Color32::from_rgb(224, 177, 111);
const RED: Color32 = Color32::from_rgb(222, 116, 124);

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
            self.set_status(format!("Detected {} destination path(s).", paths.len()), true);
        } else {
            self.set_status(
                format!("No confirmed {} destination folder was found.", self.to.name()),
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
                source.len(), destination.len()
            ),
            !source.is_empty() && !destination.is_empty(),
        );
    }

    fn scan(&mut self) {
        match scanner::scan(std::path::Path::new(&self.src)) {
            Ok(entries) => {
                self.set_status(format!("Scan complete. {} valid save(s) found.", entries.len()), true);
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
        match transfer::transfer(&self.entries, std::path::Path::new(&self.dst), self.to.name()) {
            Ok(_) => self.set_status(
                format!("Transfer complete. {} save(s) copied after backup.", selected),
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
            ui.add_space(10.0);
            draw_header(ui, self.logo_texture.as_ref(), &self.status, self.status_ok);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("TRANSFER WORKSPACE").strong().size(16.0).color(TEXT));
                    ui.label(RichText::new("Choose where saves are read from and copied to.").size(11.0).color(MUTED));
                });
                ui.add_space(12.0);
                if quiet_button(ui, "Swap").clicked() {
                    std::mem::swap(&mut self.from, &mut self.to);
                    std::mem::swap(&mut self.src, &mut self.dst);
                }
                if quiet_button(ui, "Detect both").clicked() { self.detect_both(); }
                if quiet_button(ui, "Scan drives").clicked() { self.detect_both(); }
                if quiet_button(ui, "Check updates").clicked() { self.check_update(); }
            });

            ui.add_space(10.0);
            ui.columns(2, |columns| {
                let source_clicked = path_card(
                    &mut columns[0], "SOURCE", "READ ONLY", &mut self.from, &mut self.src, PINK
                );
                let destination_clicked = path_card(
                    &mut columns[1], "DESTINATION", "COPY TARGET", &mut self.to, &mut self.dst, CYAN
                );
                if source_clicked { self.detect_source(); }
                if destination_clicked { self.detect_destination(); }
            });

            ui.add_space(12.0);
            let selected = self.entries.iter().filter(|e| e.selected).count();
            let manual = self.entries.iter().filter(|e| e.kind == SaveKind::Manual).count();
            let autosave = self.entries.iter().filter(|e| e.kind == SaveKind::Autosave).count();

            egui::Frame::group(ui.style())
                .fill(PANEL)
                .stroke(Stroke::new(1.0, BORDER))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("SAVE LIBRARY").strong().size(15.0).color(TEXT));
                            ui.label(RichText::new("Scan, review and select the saves to transfer.").size(11.0).color(MUTED));
                        });
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, "Transfer selected").clicked() { self.transfer(); }
                            if quiet_button(ui, "Clear").clicked() {
                                for entry in &mut self.entries { entry.selected = false; }
                            }
                            if quiet_button(ui, "Select all").clicked() {
                                for entry in &mut self.entries { entry.selected = true; }
                            }
                            if quiet_button(ui, "Scan saves").clicked() { self.scan(); }
                        });
                    });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        stat_card(ui, "DISCOVERED", self.entries.len().to_string(), CYAN);
                        stat_card(ui, "SELECTED", selected.to_string(), PINK);
                        stat_card(ui, "MANUAL", manual.to_string(), Color32::from_rgb(174, 157, 213));
                        stat_card(ui, "AUTOSAVE", autosave.to_string(), AMBER);
                        ui.add_space(8.0);
                        ui.checkbox(&mut self.show_manual, "Manual");
                        ui.checkbox(&mut self.show_autosave, "Autosave");
                    });

                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(PANEL_ALT)
                        .stroke(Stroke::new(1.0, BORDER))
                        .inner_margin(egui::Margin::same(7))
                        .show(ui, |ui| {
                            egui::ScrollArea::both().max_height(300.0).show(ui, |ui| {
                                egui::Grid::new("save_table")
                                    .striped(true)
                                    .min_col_width(58.0)
                                    .spacing(Vec2::new(12.0, 8.0))
                                    .show(ui, |ui| {
                                        for header in ["", "SLOT", "TYPE", "TITLE", "PROGRESS", "VERSION", "SIZE", "MODIFIED", "STATUS"] {
                                            ui.label(RichText::new(header).strong().size(10.0).color(MUTED));
                                        }
                                        ui.end_row();

                                        for entry in &mut self.entries {
                                            if (entry.kind == SaveKind::Manual && !self.show_manual)
                                                || (entry.kind == SaveKind::Autosave && !self.show_autosave) {
                                                continue;
                                            }
                                            ui.checkbox(&mut entry.selected, "");
                                            ui.label(RichText::new(&entry.name).strong().color(TEXT));
                                            let kind_color = if entry.kind == SaveKind::Autosave { AMBER } else { Color32::from_rgb(174, 157, 213) };
                                            ui.label(RichText::new(entry.kind.label()).color(kind_color));
                                            ui.label(RichText::new(&entry.info.title).color(TEXT));
                                            ui.label(RichText::new(entry.info.progress.map(|p| format!("{p}%")).unwrap_or_else(|| "—".into())).color(MUTED));
                                            ui.label(RichText::new(&entry.version).color(MUTED));
                                            ui.label(RichText::new(format!("{} KB", entry.data.len() / 1024)).color(MUTED));
                                            ui.label(RichText::new(&entry.modified).color(MUTED));
                                            ui.label(RichText::new("VALID").strong().color(GREEN));
                                            ui.end_row();
                                        }
                                    });
                            });
                        });
                    if self.entries.is_empty() {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("No save files loaded").strong().color(TEXT));
                            ui.label(RichText::new("Set both folders above, then scan the source directory.").size(11.0).color(MUTED));
                        });
                    }
                });

            ui.add_space(10.0);
            draw_status(ui, &self.status, self.status_ok);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("BACKUP PROTECTION").strong().size(10.0).color(GREEN));
                ui.label(RichText::new("A backup is created automatically before every transfer. Source files are never deleted.").size(10.0).color(MUTED));
            });
        });
    }
}

fn draw_header(
    ui: &mut egui::Ui,
    logo: Option<&egui::TextureHandle>,
    status: &str,
    status_ok: bool,
) {
    egui::Frame::group(ui.style())
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(texture) = logo {
                    ui.add(egui::Image::from_texture(texture).fit_to_exact_size(Vec2::splat(62.0)));
                    ui.add_space(5.0);
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new("GTA VI").strong().size(23.0).color(TEXT));
                    ui.label(RichText::new("SAVE TRANSFER MANAGER").strong().size(11.0).color(PINK));
                    ui.label(RichText::new("Offline  ·  Safe  ·  Byte-preserving").size(10.0).color(MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dot = if status_ok { GREEN } else { RED };
                    ui.label(RichText::new(if status_ok { "READY" } else { "ATTENTION" }).strong().size(10.0).color(dot));
                });
            });
        });
    let _ = status;
}

fn path_card(
    ui: &mut egui::Ui,
    heading: &str,
    subtitle: &str,
    emulator: &mut Emulator,
    value: &mut String,
    accent: Color32,
) -> bool {
    let mut detect_clicked = false;
    egui::Frame::group(ui.style())
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(heading).strong().size(13.0).color(accent));
                    ui.label(RichText::new(subtitle).size(10.0).color(MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(if value.trim().is_empty() { "NOT SET" } else { "PATH SET" }).size(9.0).strong().color(if value.trim().is_empty() { AMBER } else { GREEN }));
                });
            });
            ui.add_space(9.0);
            ui.label(RichText::new("EMULATOR").size(10.0).color(MUTED));
            egui::ComboBox::from_id_salt(format!("{heading}-emulator"))
                .selected_text(emulator.name())
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for choice in all_emulators() {
                        ui.selectable_value(emulator, choice, choice.name());
                    }
                });
            ui.add_space(7.0);
            ui.label(RichText::new("SAVE FOLDER").size(10.0).color(MUTED));
            ui.add(
                egui::TextEdit::singleline(value)
                    .desired_width(f32::INFINITY)
                    .hint_text("Choose or detect a save folder"),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if quiet_button(ui, "Detect path").clicked() { detect_clicked = true; }
                if quiet_button(ui, "Browse…").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        *value = path.display().to_string();
                    }
                }
            });
        });
    detect_clicked
}

fn all_emulators() -> [Emulator; 32] {
    [
        Emulator::Vodka, Emulator::Tequila, Emulator::Victory, Emulator::Mandy,
        Emulator::VodkaContinued, Emulator::LarpCity, Emulator::MiniXs, Emulator::LarpAmd,
        Emulator::VictoryBogdy, Emulator::JustCity, Emulator::VictoryXmem, Emulator::Darner,
        Emulator::ReVictory, Emulator::ReVictoryRdna3, Emulator::KestrelNext, Emulator::VictoryRx580,
        Emulator::Leila, Emulator::ReVive, Emulator::VodkaRdna, Emulator::DarlingLucia,
        Emulator::Gimmzy, Emulator::Kelvaroq, Emulator::Yotikz, Emulator::Clancy,
        Emulator::LarpMoreBetter, Emulator::Palmline, Emulator::Suspect, Emulator::Coroq,
        Emulator::Vcrr, Emulator::CnfLarpCommunity, Emulator::CnfLarpAmd, Emulator::CnfLarp,
    ]
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: String, accent: Color32) {
    egui::Frame::new()
        .fill(PANEL_ALT)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_min_width(104.0);
            ui.label(RichText::new(label).strong().size(9.0).color(MUTED));
            ui.label(RichText::new(value).strong().size(19.0).color(accent));
        });
}

fn quiet_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(TEXT))
            .fill(PANEL_ALT)
            .stroke(Stroke::new(1.0, BORDER))
            .min_size(Vec2::new(72.0, 29.0)),
    )
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().size(11.0).color(Color32::from_rgb(28, 20, 29)))
            .fill(PINK)
            .stroke(Stroke::new(1.0, PINK))
            .min_size(Vec2::new(142.0, 31.0)),
    )
}

fn draw_status(ui: &mut egui::Ui, status: &str, ok: bool) {
    let color = if ok { GREEN } else { RED };
    egui::Frame::group(ui.style())
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("STATUS").strong().size(10.0).color(color));
                ui.label(RichText::new(status).size(11.0).color(TEXT));
            });
        });
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG;
    visuals.panel_fill = BG;
    visuals.extreme_bg_color = Color32::from_rgb(12, 13, 19);
    visuals.faint_bg_color = PANEL_ALT;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.inactive.bg_fill = PANEL_ALT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(53, 42, 57);
    visuals.widgets.active.bg_fill = Color32::from_rgb(100, 55, 82);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, PINK);
    visuals.selection.bg_fill = Color32::from_rgb(112, 61, 91);
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.override_text_color = Some(TEXT);
    visuals.hyperlink_color = CYAN;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 7.0);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(7);
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(7);
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(7);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(7);
    });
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
                    fonts.families.entry(family).or_default().insert(0, "windows_unicode".into());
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
        .with_inner_size([1180.0, 820.0])
        .with_min_inner_size([900.0, 680.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!(
        "../assets/gta6-save-transfer-reference.png"
    )) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "GTA VI SAVE TRANSFER",
        options,
        Box::new(|_| Ok(Box::new(App::default()))),
    )
}
