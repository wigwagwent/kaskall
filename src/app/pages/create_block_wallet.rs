use crate::app::{AppState, SnailCallApp};

impl SnailCallApp {
    pub fn render_create_block_wallet(&mut self, ui: &mut egui::Ui) {
        let safe_rect = self.keyboard.safe_rect(ui.ctx());
        let is_mobile = ui.available_width() < 600.0;

        // Responsive spacing
        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        egui::ScrollArea::vertical()
            .max_height(safe_rect.height())
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(spacing_lg);

                    // Content width
                    let max_width = if is_mobile {
                        ui.available_width() - (side_margin * 2.0)
                    } else {
                        700.0_f32.min(ui.available_width() - 80.0)
                    };
                    ui.set_max_width(max_width);

                    // Header with back button
                    ui.horizontal(|ui| {
                        let heading_size = if is_mobile { 24.0 } else { 32.0 };
                        ui.heading(egui::RichText::new("✨ Create New Wallet").size(heading_size));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("←").size(24.0)).clicked() {
                                self.app_state = AppState::CreateAccount;
                            }
                        });
                    });

                    ui.add_space(spacing_md);

                    // Main form
                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        // Seed Password Field
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Seed Password (25th Word)")
                                    .size(18.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new("Optional - Adds extra security to your seed phrase")
                                    .size(13.0)
                                    .color(egui::Color32::GRAY),
                            );
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let mut temp_password = self.seed_password.clone().unwrap_or_default();
                            ui.add(
                                egui::TextEdit::singleline(&mut temp_password)
                                    .password(true)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(18.0))
                                    .hint_text("Leave empty for no seed password"),
                            );

                            self.seed_password = if temp_password.is_empty() {
                                None
                            } else {
                                Some(temp_password)
                            };

                            ui.add_space(spacing_sm);

                            // Warning message
                            ui.label(
                                egui::RichText::new(
                                    "⚠ If you set a seed password, you'll need it to recover your wallet",
                                )
                                .size(13.0)
                                .color(egui::Color32::from_rgb(255, 165, 0)),
                            );
                        });

                        ui.add_space(spacing_sm);

                        // Error display
                        if let Some(error) = &self.create_account_error {
                            ui.vertical_centered(|ui| {
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    egui::RichText::new(format!("⚠ {}", error)).size(13.0),
                                );
                            });
                            ui.add_space(spacing_sm);
                        }
                    });

                    ui.add_space(spacing_sm);

                    // Generate Wallet Button
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    let generate_btn = egui::Button::new(
                        egui::RichText::new("🎲 Generate Wallet")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(50, 200, 100))
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(generate_btn).clicked() {
                        match self.create_wallet() {
                            Ok(()) => {
                                self.create_account_error = None;
                                self.app_state = AppState::ViewCreatedSeed;
                            }
                            Err(e) => {
                                self.create_account_error = Some(e.to_string());
                            }
                        }
                    }

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }
}
