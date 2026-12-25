use crate::modules::{
    find_kotor_installations, validate_game_directory, GamePatcher, HUD_PACKS,
};
use eframe::egui;

pub struct PatcherApp {
    pub install_path: String,
    pub width: u32,
    pub height: u32,
    pub log: String,
    window_size: egui::Vec2,
    patcher: Option<GamePatcher>,
    auto_detected_paths: Vec<String>,
    selected_hud_pack_index: Option<usize>,
}

impl Default for PatcherApp {
    fn default() -> Self {
        let auto_detected = find_kotor_installations();
        let install_path = auto_detected.first().cloned().unwrap_or_default();

        Self {
            install_path,
            width: 1920,
            height: 1080,
            log: String::new(),
            window_size: egui::Vec2::new(500.0, 650.0),
            patcher: None,
            auto_detected_paths: auto_detected,
            selected_hud_pack_index: Some(3),
        }
    }
}

impl PatcherApp {
    pub fn new() -> Self {
        let mut app = Self::default();
        if !app.install_path.is_empty() {
            app.add_log_entry("✓ Auto-detected KOTOR installation");
        }
        app
    }

    fn render_header(&self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("KOTOR Resolution Patcher")
                    .size(20.0)
                    .strong()
                    .color(egui::Color32::from_rgb(100, 150, 200)),
            );
            ui.label(
                egui::RichText::new("Star Wars: Knights of the Old Republic")
                    .size(12.0)
                    .italics()
                    .color(egui::Color32::from_rgb(150, 150, 150)),
            );
            ui.add_space(5.0);
            ui.separator();
            ui.add_space(10.0);
        });
    }

    fn render_path_selection(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.label(
                egui::RichText::new("Game Installation Path")
                    .size(14.0)
                    .strong(),
            );
            ui.add_space(5.0);

            // Show auto-detected paths if available
            if !self.auto_detected_paths.is_empty() && self.install_path.is_empty() {
                let paths = self.auto_detected_paths.clone();
                ui.horizontal(|ui| {
                    ui.label("Auto-detected:");
                    for path in &paths {
                        if ui
                            .button(format!("Use {}", path.split('/').last().unwrap_or(path)))
                            .clicked()
                        {
                            self.install_path = path.clone();
                            self.add_log_entry("✓ Using auto-detected path");
                        }
                    }
                });
                ui.add_space(5.0);
            }

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.install_path)
                        .hint_text("Select your KOTOR installation folder...")
                        .desired_width(350.0),
                );

                if ui.button("Browse").clicked() {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        self.install_path = folder.display().to_string();
                        self.add_log_entry("✓ Game folder selected");
                    }
                }
            });

            // Validate current path
            if !self.install_path.is_empty() {
                let is_valid = validate_game_directory(&self.install_path);
                ui.horizontal(|ui| {
                    if is_valid {
                        ui.label(
                            egui::RichText::new("✓ Valid KOTOR installation")
                                .color(egui::Color32::from_rgb(100, 200, 100)),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("⚠ Invalid installation path")
                                .color(egui::Color32::from_rgb(200, 100, 100)),
                        );
                    }
                });
            }
        });
        ui.add_space(10.0);
    }

    fn render_resolution_settings(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.label(
                egui::RichText::new("Resolution Settings")
                    .size(14.0)
                    .strong(),
            );
            ui.add_space(5.0);

            ui.label(
                egui::RichText::new("Resolution (WSGF HUD Packs)")
                    .size(12.0)
                    .strong(),
            );

            egui::ComboBox::from_id_salt("resolution_pack_select")
                .selected_text(match self.selected_hud_pack_index {
                    Some(index) => format!(
                        "{} ({}x{})",
                        HUD_PACKS[index].name, HUD_PACKS[index].width, HUD_PACKS[index].height
                    ),
                    None => "Select a resolution...".to_string(),
                })
                .show_ui(ui, |ui| {
                    for (index, pack) in HUD_PACKS.iter().enumerate() {
                        let label = format!("{} ({}x{})", pack.name, pack.width, pack.height);
                        if ui
                            .selectable_label(self.selected_hud_pack_index == Some(index), label)
                            .clicked()
                        {
                            self.selected_hud_pack_index = Some(index);
                            self.width = pack.width;
                            self.height = pack.height;
                            self.add_log_entry(&format!(
                                "Resolution selected: {} ({}x{})",
                                pack.name, pack.width, pack.height
                            ));
                        }
                    }
                });
        });
        ui.add_space(10.0);
    }

    fn render_actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let patch_button = egui::Button::new(
                egui::RichText::new("🔧 Patch Game")
                    .strong()
                    .color(egui::Color32::WHITE),
            )
            .fill(egui::Color32::from_rgb(50, 150, 50))
            .min_size(egui::Vec2::new(100.0, 30.0));

            if ui.add(patch_button).clicked() {
                if self.install_path.is_empty() {
                    self.add_log_entry("❌ Please select a KOTOR installation path");
                } else if !validate_game_directory(&self.install_path) {
                    self.add_log_entry("❌ Invalid KOTOR installation path");
                } else {
                    self.patcher = Some(GamePatcher::new(self.install_path.clone()));
                    self.add_log_entry("🔄 Starting patch process...");

                    let patcher = GamePatcher::new(self.install_path.clone());
                    match patcher.validate_installation() {
                        Ok(true) => {
                            self.add_log_entry("✓ Installation validated");

                            if let Err(e) = patcher.backup_ini() {
                                self.add_log_entry(&format!("⚠️ Backup warning: {}", e));
                            } else {
                                self.add_log_entry("✓ Configuration backup created");
                            }

                            self.add_log_entry(
                                "🔄 Downloading editable executable and applying patch...",
                            );
                            if let Err(e) = patcher.apply_exe_patch(self.width, self.height) {
                                self.add_log_entry(&format!("❌ EXE patch failed: {}", e));
                                return;
                            }
                            self.add_log_entry("✓ EXE patch applied");

                            match patcher.patch_resolution(self.width, self.height) {
                                Ok(_) => {
                                    self.add_log_entry(&format!(
                                        "✓ Resolution set to {}x{}",
                                        self.width, self.height
                                    ));
                                }
                                Err(e) => {
                                    self.add_log_entry(&format!("❌ Resolution patch failed: {}", e));
                                    return;
                                }
                            }

                            if let Some(index) = self.selected_hud_pack_index {
                                let pack = HUD_PACKS[index];
                                self.add_log_entry(&format!(
                                    "🔄 Downloading HUD pack: {} ({}x{})",
                                    pack.name, pack.width, pack.height
                                ));
                                if let Err(e) = patcher.apply_hud_pack(pack) {
                                    self.add_log_entry(&format!("❌ HUD pack failed: {}", e));
                                    return;
                                }
                                self.add_log_entry(&format!(
                                    "✓ HUD pack installed to Override: {} ({}x{})",
                                    pack.name, pack.width, pack.height
                                ));
                            }

                            self.add_log_entry("✅ Patch completed successfully!");
                        }
                        Ok(false) => {
                            self.add_log_entry("❌ Installation validation failed");
                        }
                        Err(e) => {
                            self.add_log_entry(&format!("❌ Validation error: {}", e));
                        }
                    }
                }
            }

            let restore_button = egui::Button::new(egui::RichText::new("↩️ Restore").strong())
                .fill(egui::Color32::from_rgb(200, 150, 50))
                .min_size(egui::Vec2::new(80.0, 30.0));

            if ui.add(restore_button).clicked() {
                if self.install_path.is_empty() {
                    self.add_log_entry("❌ Please select a KOTOR installation path");
                } else {
                    let patcher = GamePatcher::new(self.install_path.clone());
                    self.add_log_entry("🔄 Starting restore process...");

                    match patcher.restore_backup() {
                        Ok(_) => {
                            self.add_log_entry("✓ Configuration restored from backup");
                        }
                        Err(e) => {
                            self.add_log_entry(&format!("❌ Restore failed: {}", e));
                        }
                    }
                }
            }

            if ui.button("Clear Log").clicked() {
                self.log.clear();
            }
        });
        ui.add_space(10.0);
    }

    fn render_log(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Activity Log").size(14.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("Lines: {}", self.log.lines().count()));
                });
            });

            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("log_scroll")
                .max_height(200.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.log)
                            .desired_rows(10)
                            .lock_focus(true)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
        });
    }

    fn add_log_entry(&mut self, message: &str) {
        use chrono::Local;
        let timestamp = Local::now().format("%H:%M:%S");
        self.log.push_str(&format!("[{}] {}\n", timestamp, message));
    }
}

impl eframe::App for PatcherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set window size and center it
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(self.window_size));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(5.0);

            self.render_header(ui);
            self.render_path_selection(ui);
            self.render_resolution_settings(ui);
            self.render_actions(ui);
            self.render_log(ui);

            ui.add_space(5.0);
        });
    }
}
