use crate::app::{AppState, SnailCallApp};

impl SnailCallApp {
    pub fn render_import_block_priv_key(&mut self, ui: &mut egui::Ui) {
        let safe_rect = self.keyboard.safe_rect(ui.ctx());
        let is_mobile = ui.available_width() < 600.0;

        // Responsive spacing
        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };

        // Element sizing
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        // Validation
        let is_valid = !self.private_key_bytes.is_empty();

        egui::ScrollArea::vertical()
            .max_height(safe_rect.height())
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(spacing_lg);

                    // Content width management
                    let max_width = if is_mobile {
                        ui.available_width() - (side_margin * 2.0)
                    } else {
                        700.0_f32.min(ui.available_width() - 80.0)
                    };

                    ui.set_max_width(max_width);

                    // Header with cancel button
                    ui.horizontal(|ui| {
                        let heading_size = if is_mobile { 24.0 } else { 32.0 };
                        ui.heading(
                            egui::RichText::new("🔑 Import from Private Key").size(heading_size),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("❌").size(24.0)).clicked() {
                                self.app_state = AppState::CreateAccount;
                            }
                        });
                    });

                    ui.add_space(spacing_md);

                    // Main form group
                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        // Private Key Input Field
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Private Key").size(18.0).strong());
                            ui.add_space(4.0);

                            ui.label(
                                egui::RichText::new("Enter your wallet's private key")
                                    .size(13.0)
                                    .color(egui::Color32::GRAY),
                            );
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            ui.add(
                                egui::TextEdit::singleline(&mut self.private_key_bytes)
                                    .password(true)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(18.0))
                                    .hint_text("Enter private key"),
                            );

                            ui.add_space(12.0);

                            // Warning message
                            ui.label(
                                egui::RichText::new("⚠️ Never share your private key with anyone")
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

                    // Buttons
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    // Primary Import Button
                    let import_btn = egui::Button::new(
                        egui::RichText::new("📥 Import Wallet")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(if is_valid {
                        egui::Color32::from_rgb(50, 200, 100)
                    } else {
                        egui::Color32::from_rgb(120, 120, 120)
                    })
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add_enabled(is_valid, import_btn).clicked() {
                        match self.import_wallet_from_priv_key() {
                            Ok(()) => {
                                self.try_create_account();
                                self.create_account_error = None;
                                self.app_state = AppState::SnailCall;
                            }
                            Err(e) => {
                                self.create_account_error = Some(e.to_string());
                            }
                        }
                    }

                    ui.add_space(15.0);

                    // Secondary Back Button
                    let back_btn = egui::Button::new(egui::RichText::new("← Back").size(15.0))
                        .fill(egui::Color32::from_gray(60))
                        .min_size(egui::vec2(button_width, button_height));

                    if ui.add(back_btn).clicked() {
                        self.app_state = AppState::CreateAccount;
                    }

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }
}
