use crate::app::{AppState, SnailCallApp, features::account_settings::GeneralAccountSettings};

impl SnailCallApp {
    pub fn render_import_block_seed(&mut self, ui: &mut egui::Ui) {
        let safe_rect = self.keyboard.safe_rect(ui.ctx());
        let is_mobile = ui.available_width() < 600.0;

        // Responsive spacing
        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };

        // Element sizing
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        egui::ScrollArea::vertical()
            .max_height(safe_rect.height())
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(spacing_lg);

                    // Main form with responsive width
                    let max_width = if is_mobile {
                        ui.available_width() - (side_margin * 2.0)
                    } else {
                        700.0_f32.min(ui.available_width() - 80.0)
                    };

                    ui.set_max_width(max_width);

                    // Heading with back button on same line
                    ui.horizontal(|ui| {
                        let heading_size = if is_mobile { 24.0 } else { 32.0 };
                        ui.heading(
                            egui::RichText::new("📝 Import from Seed Phrase").size(heading_size),
                        );

                        // Push back button to the right
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("❌").size(24.0)).clicked() {
                                self.app_state = AppState::CreateAccount;
                            }
                        });
                    });

                    ui.add_space(spacing_md);

                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        // Seed Phrase Section
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Seed Phrase (12 or 24 words)")
                                    .size(18.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Paste your seed phrase into any box to auto-fill",
                                )
                                .size(13.0)
                                .color(egui::Color32::GRAY),
                            );
                            ui.add_space(spacing_sm);

                            // Responsive grid layout
                            let (cols, word_width) = if is_mobile {
                                (3, 85.0) // 3 columns on mobile
                            } else {
                                (6, 85.0) // 6 columns on desktop
                            };

                            let rows = 24 / cols;

                            for row in 0..rows {
                                ui.horizontal(|ui| {
                                    // Center the grid
                                    let grid_width =
                                        cols as f32 * (word_width + ui.spacing().item_spacing.x);
                                    let padding =
                                        (ui.available_width() - grid_width).max(0.0) / 2.0;
                                    ui.add_space(padding);

                                    for col in 0..cols {
                                        let idx = row * cols + col;
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{}", idx + 1))
                                                    .size(10.0)
                                                    .color(egui::Color32::GRAY),
                                            );

                                            let response =
                                                ui.add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.seed_words[idx],
                                                    )
                                                    .desired_width(word_width)
                                                    .font(egui::FontId::proportional(
                                                        if is_mobile { 15.0 } else { 16.0 },
                                                    ))
                                                    .hint_text("word"),
                                                );

                                            // Handle paste detection
                                            if response.changed() {
                                                let current_text = &self.seed_words[idx];

                                                // Check if pasted text contains spaces (multiple words)
                                                if current_text.contains(' ') {
                                                    let words: Vec<String> = current_text
                                                        .split_whitespace()
                                                        .map(|s| s.to_string())
                                                        .collect();

                                                    // Fill from the beginning
                                                    for (i, word) in words.iter().enumerate() {
                                                        if i < 24 {
                                                            self.seed_words[i] = word.clone();
                                                        }
                                                    }

                                                    // Clear remaining boxes if less than 24 words
                                                    for i in words.len()..24 {
                                                        self.seed_words[i].clear();
                                                    }
                                                }
                                            }
                                        });
                                    }
                                });
                                ui.add_space(5.0);
                            }
                        });

                        // Validation message
                        let word_count = self.seed_words.iter().filter(|w| !w.is_empty()).count();
                        if word_count > 0 && word_count != 12 && word_count != 24 {
                            ui.add_space(8.0);
                            ui.vertical_centered(|ui| {
                                ui.colored_label(
                                    egui::Color32::from_rgb(255, 165, 0),
                                    egui::RichText::new(format!(
                                        "⚠ Seed must be exactly 12 or 24 words (currently: {})",
                                        word_count
                                    ))
                                    .size(13.0),
                                );
                            });
                        }

                        ui.add_space(spacing_md);
                        ui.separator();
                        ui.add_space(spacing_sm);

                        // Optional Seed Password Section
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Seed Password (25th Word)")
                                    .size(18.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new("Optional - Only if your seed has a password")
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
                                    .hint_text("Leave empty if no seed password"),
                            );
                            self.seed_password = if temp_password.is_empty() {
                                None
                            } else {
                                Some(temp_password)
                            };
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

                    // Validation check
                    let import_enabled = {
                        let word_count = self.seed_words.iter().filter(|w| !w.is_empty()).count();
                        word_count == 12 || word_count == 24
                    };

                    // Primary Import Button
                    let import_btn = egui::Button::new(
                        egui::RichText::new("📥 Import Wallet")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(if import_enabled {
                        egui::Color32::from_rgb(50, 200, 100)
                    } else {
                        egui::Color32::from_rgb(120, 120, 120)
                    })
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add_enabled(import_enabled, import_btn).clicked() {
                        match self.import_wallet_from_mnemonic() {
                            Ok(()) => {
                                self.create_account_error = None;

                                self.active_account = Some(GeneralAccountSettings {
                                    login_settings: self.create_account.lginset.clone(),
                                    account_settings: self.create_account.accset.clone(),
                                    wallet_info: self.import_wallet.wallet.clone().unwrap(),
                                    contacts: Default::default(),
                                });
                                self.try_create_account();
                                self.app_state = AppState::SnailCall;
                                self.seed_words = [(); 24].map(|_| String::new());
                                self.seed_password = None;
                            }
                            Err(e) => {
                                self.create_account_error = Some(e.to_string());
                            }
                        }
                    }

                    ui.add_space(15.0);

                    // Secondary Back Button
                    let back_btn =
                        egui::Button::new(egui::RichText::new("← Back").size(if is_mobile {
                            16.0
                        } else {
                            18.0
                        }))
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
