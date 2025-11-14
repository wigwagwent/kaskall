use crate::app::{AppState, SnailCallApp, features::account::ConfirmationLevel};

impl SnailCallApp {
    pub fn render_create_account(&mut self, ui: &mut egui::Ui) {
        let safe_rect = self.keyboard.safe_rect(ui.ctx());
        let is_mobile = ui.available_width() < 600.0;

        // Responsive spacing
        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };

        // Element sizing
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        // Check if form is valid
        let is_valid = self.create_account.validate();

        egui::ScrollArea::vertical()
            .max_height(safe_rect.height())
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(spacing_lg);

                    // Main form with responsive width and proper margins
                    let max_width = if is_mobile {
                        ui.available_width() - (side_margin * 2.0)
                    } else {
                        700.0_f32.min(ui.available_width() - 80.0)
                    };

                    ui.set_max_width(max_width);

                    // Heading with cancel button on same line
                    ui.horizontal(|ui| {
                        let heading_size = if is_mobile { 24.0 } else { 32.0 };
                        ui.heading(egui::RichText::new("➕ Create New Account").size(heading_size));

                        // Push cancel button to the right
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("❌").size(24.0)).clicked() {
                                self.app_state = AppState::AccountSelection;
                            }
                        });
                    });

                    ui.add_space(spacing_md);

                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        // Account Name - centered and limited width
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Account Name").size(18.0).strong());
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let text_edit = egui::TextEdit::singleline(
                                &mut self.create_account.lginset.account_name,
                            )
                            .desired_width(text_width)
                            .font(egui::FontId::proportional(18.0))
                            .hint_text("Enter a name for this account");

                            ui.add(text_edit);

                            // Show error if field was touched and is now invalid
                            if self.create_account.display_account_name_error() {
                                if let Err(error_msg) = self.create_account.validate_account_name()
                                {
                                    ui.add_space(4.0);
                                    ui.colored_label(
                                        egui::Color32::from_rgb(220, 50, 50),
                                        egui::RichText::new(format!("⚠ {}", error_msg)).size(13.0),
                                    );
                                }
                            }
                        });

                        ui.add_space(spacing_md);

                        // Security Options
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Security Options").size(18.0).strong());

                            ui.checkbox(
                                &mut self.create_account.lginset.require_password,
                                egui::RichText::new("🔑 Require password to unlock").size(15.0),
                            );
                        });

                        // Password fields
                        if self.create_account.lginset.require_password {
                            ui.add_space(spacing_sm);

                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("Account Password").size(18.0).strong(),
                                );
                                ui.add_space(8.0);

                                let text_width = if is_mobile {
                                    ui.available_width() - 20.0
                                } else {
                                    400.0_f32.min(ui.available_width() - 40.0)
                                };

                                ui.add(
                                    egui::TextEdit::singleline(
                                        self.create_account
                                            .password
                                            .get_or_insert_with(String::new),
                                    )
                                    .password(true)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(18.0))
                                    .hint_text("Enter password"),
                                );

                                // Show error if field was touched and is now invalid
                                if self.create_account.display_password_error() {
                                    if let Err(error_msg) = self.create_account.validate_password()
                                    {
                                        ui.add_space(4.0);
                                        ui.colored_label(
                                            egui::Color32::from_rgb(220, 50, 50),
                                            egui::RichText::new(format!("⚠ {}", error_msg))
                                                .size(13.0),
                                        );
                                    }
                                }
                            });
                        }

                        ui.add_space(spacing_md);

                        // Confirmation Level Slider
                        ui.separator();
                        ui.add_space(spacing_sm);

                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Confirmation Level")
                                    .size(18.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Choose when to confirm transactions before sending",
                                )
                                .size(13.0)
                                .color(egui::Color32::GRAY),
                            );
                            ui.add_space(12.0);

                            // Full width slider
                            let slider_width = ui.available_width() - 80.0;

                            ui.horizontal(|ui| {
                                ui.add_space(40.0);

                                let mut index =
                                    self.create_account.accset.send_confirm_level.to_index();

                                // Set the slider width via style
                                ui.style_mut().spacing.slider_width = slider_width;
                                ui.style_mut().spacing.slider_rail_height = 20.0;
                                ui.style_mut().spacing.interact_size.y = 30.0;

                                let slider = egui::Slider::new(&mut index, 0..=3).show_value(false);

                                if ui.add(slider).changed() {
                                    self.create_account.accset.send_confirm_level =
                                        ConfirmationLevel::from_index(index);
                                }

                                ui.add_space(40.0);
                            });

                            ui.add_space(10.0);

                            // Labels for the options with descriptions
                            let levels = ConfirmationLevel::all();

                            // Calculate proper spacing for labels
                            let total_width = ui.available_width();
                            let usable_width = total_width - 80.0;
                            let label_width = usable_width / 4.0;

                            ui.horizontal(|ui| {
                                ui.add_space(20.0);

                                for (i, level) in levels.iter().enumerate() {
                                    let is_selected = i
                                        == self.create_account.accset.send_confirm_level.to_index();

                                    ui.vertical(|ui| {
                                        ui.set_width(label_width);

                                        let alignment = if i == 0 {
                                            egui::Align::LEFT
                                        } else if i == levels.len() - 1 {
                                            egui::Align::RIGHT
                                        } else {
                                            egui::Align::Center
                                        };

                                        ui.with_layout(egui::Layout::top_down(alignment), |ui| {
                                            let title_text = egui::RichText::new(level.as_str())
                                                .size(if is_mobile { 11.5 } else { 13.0 })
                                                .color(if is_selected {
                                                    egui::Color32::from_rgb(100, 150, 255)
                                                } else {
                                                    egui::Color32::LIGHT_GRAY
                                                });

                                            ui.label(title_text);

                                            let desc_text =
                                                egui::RichText::new(level.description())
                                                    .size(if is_mobile { 9.5 } else { 10.5 })
                                                    .color(egui::Color32::DARK_GRAY);

                                            ui.label(desc_text);
                                        });
                                    });
                                }

                                ui.add_space(20.0);
                            });
                        });

                        ui.add_space(spacing_sm);

                        // Error display
                        if let Some(error) = &self.create_account_error {
                            ui.vertical_centered(|ui| {
                                ui.colored_label(egui::Color32::RED, error);
                            });
                            ui.add_space(spacing_sm);
                        }
                    });

                    ui.add_space(spacing_sm);

                    // Buttons with matching width
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    // Primary Create Wallet Button - grey out if invalid
                    let create_wallet_btn = egui::Button::new(
                        egui::RichText::new("✨ Create Wallet")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(if is_valid {
                        egui::Color32::from_rgb(50, 200, 100)
                    } else {
                        egui::Color32::from_rgb(120, 120, 120)
                    })
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(create_wallet_btn).clicked() {
                        if !self.create_account.validate() {
                            self.create_account.set_errors();
                        } else {
                            self.app_state = AppState::CreateBlockWallet;
                        }
                    }

                    ui.add_space(15.0);

                    // Import buttons - stack vertically on mobile, horizontal on desktop
                    if is_mobile {
                        let import_seed_btn = egui::Button::new(
                            egui::RichText::new("📝 Import from Seed").size(15.0),
                        )
                        .fill(if is_valid {
                            egui::Color32::from_gray(60)
                        } else {
                            egui::Color32::from_gray(100)
                        })
                        .min_size(egui::vec2(button_width, button_height));

                        if ui.add(import_seed_btn).clicked() {
                            if !self.create_account.validate() {
                                self.create_account.set_errors();
                            } else {
                                self.app_state = AppState::ImportBlockSeed;
                            }
                        }

                        ui.add_space(10.0);

                        let import_key_btn = egui::Button::new(
                            egui::RichText::new("🔑 Import from Priv Key").size(15.0),
                        )
                        .fill(if is_valid {
                            egui::Color32::from_gray(60)
                        } else {
                            egui::Color32::from_gray(100)
                        })
                        .min_size(egui::vec2(button_width, button_height));

                        if ui.add(import_key_btn).clicked() {
                            if !self.create_account.validate() {
                                self.create_account.set_errors();
                            } else {
                                self.app_state = AppState::ImportBlockPrivKey;
                            }
                        }
                    } else {
                        ui.vertical(|ui| {
                            let available_width = ui.available_width();
                            let btn_width = (button_width - 10.0) / 2.0;
                            let content_width = btn_width + 10.0 + btn_width;
                            let left_padding = (available_width - content_width) / 2.0;

                            ui.horizontal(|ui| {
                                ui.add_space(left_padding);

                                let import_seed_btn = egui::Button::new(
                                    egui::RichText::new("📝 Import from Seed").size(15.0),
                                )
                                .fill(if is_valid {
                                    egui::Color32::from_gray(60)
                                } else {
                                    egui::Color32::from_gray(100)
                                })
                                .min_size(egui::vec2(btn_width, button_height));

                                if ui.add(import_seed_btn).clicked() {
                                    if !self.create_account.validate() {
                                        self.create_account.set_errors();
                                    } else {
                                        self.app_state = AppState::ImportBlockSeed;
                                    }
                                }

                                ui.add_space(10.0);

                                let import_key_btn = egui::Button::new(
                                    egui::RichText::new("🔑 Import from Priv Key").size(15.0),
                                )
                                .fill(if is_valid {
                                    egui::Color32::from_gray(60)
                                } else {
                                    egui::Color32::from_gray(100)
                                })
                                .min_size(egui::vec2(btn_width, button_height));

                                if ui.add(import_key_btn).clicked() {
                                    if !self.create_account.validate() {
                                        self.create_account.set_errors();
                                    } else {
                                        self.app_state = AppState::ImportBlockPrivKey;
                                    }
                                }
                            });
                        });
                    }

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }
}
