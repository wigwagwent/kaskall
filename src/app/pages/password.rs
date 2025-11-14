use crate::app::{AppState, SnailCallApp};

impl SnailCallApp {
    pub fn render_password_entry(&mut self, ui: &mut egui::Ui) {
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

                    // Content width management
                    let max_width = if is_mobile {
                        ui.available_width() - (side_margin * 2.0)
                    } else {
                        700.0_f32.min(ui.available_width() - 80.0)
                    };
                    ui.set_max_width(max_width);

                    // Header with back button
                    ui.horizontal(|ui| {
                        let heading_size = if is_mobile { 24.0 } else { 32.0 };
                        ui.heading(egui::RichText::new("🔐 Unlock Account").size(heading_size));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("❌").size(24.0)).clicked() {
                                self.app_state = AppState::AccountSelection;
                                self.password_input.clear();
                                self.password_error = None;
                            }
                        });
                    });

                    // Account name display
                    if let Some(account) = &self.selected_account {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                account.strip_prefix("account_").unwrap_or(&account),
                            )
                            .size(18.0)
                            .color(egui::Color32::GRAY),
                        );
                    }

                    ui.add_space(spacing_md);

                    // Password input group
                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        ui.vertical_centered(|ui| {
                            // Label
                            ui.label(egui::RichText::new("Password").size(18.0).strong());
                            ui.add_space(8.0);

                            // Text input width
                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            // Password field
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.password_input)
                                    .password(true)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(18.0))
                                    .hint_text("Enter your password"),
                            );

                            // Submit on Enter key
                            if response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                self.try_unlock_account();
                            }

                            // Error display
                            if let Some(error) = &self.password_error {
                                ui.add_space(4.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    egui::RichText::new(format!("⚠ {}", error)).size(13.0),
                                );
                            }
                        });

                        ui.add_space(spacing_sm);
                    });

                    ui.add_space(spacing_sm);

                    // Buttons
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    // Primary unlock button
                    let unlock_button = egui::Button::new(
                        egui::RichText::new("🔓 Unlock")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(50, 150, 250))
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(unlock_button).clicked() {
                        self.try_unlock_account();
                    }

                    ui.add_space(10.0);

                    // Secondary back button
                    let back_button = egui::Button::new(
                        egui::RichText::new("← Back to Account Selection").size(if is_mobile {
                            15.0
                        } else {
                            16.0
                        }),
                    )
                    .fill(egui::Color32::from_gray(60))
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(back_button).clicked() {
                        self.app_state = AppState::AccountSelection;
                        self.password_input.clear();
                        self.password_error = None;
                    }

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }
}
