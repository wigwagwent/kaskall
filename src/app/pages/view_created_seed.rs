use crate::app::{AppState, SnailCallApp, features::account_settings::GeneralAccountSettings};

impl SnailCallApp {
    pub fn render_view_created_seed(&mut self, ui: &mut egui::Ui) {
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

                    // Header
                    let heading_size = if is_mobile { 24.0 } else { 32.0 };
                    ui.heading(egui::RichText::new("🔐 Your Seed Phrase").size(heading_size));
                    ui.add_space(spacing_sm);

                    // Warning message
                    ui.label(
                        egui::RichText::new(
                            "⚠️ IMPORTANT: Write down your seed phrase and keep it safe!",
                        )
                        .size(if is_mobile { 14.0 } else { 16.0 })
                        .color(egui::Color32::from_rgb(255, 165, 0))
                        .strong(),
                    );
                    ui.label(
                        egui::RichText::new(
                            "This is the ONLY way to recover your wallet. Never share it with anyone.",
                        )
                        .size(if is_mobile { 12.0 } else { 14.0 })
                        .color(egui::Color32::GRAY),
                    );
                    ui.add_space(spacing_md);

                    // Main seed display
                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        let word_count = self.seed_words.iter().filter(|w| !w.is_empty()).count();
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Seed Phrase ({} words)", word_count))
                                    .size(18.0)
                                    .strong(),
                            );
                        });
                        ui.add_space(spacing_sm);

                        // Grid of seed word boxes - responsive layout
                        let (rows, cols) = if is_mobile {
                            // Mobile: 3 columns
                            if word_count <= 12 {
                                (4, 3)
                            } else {
                                (8, 3)
                            }
                        } else {
                            // Desktop: 6 columns
                            if word_count <= 12 {
                                (2, 6)
                            } else {
                                (4, 6)
                            }
                        };

                        // Calculate word box width based on available space
                        let available_width = ui.available_width() - 20.0;
                        let word_width = (available_width / cols as f32) - 10.0;

                        for row in 0..rows {
                            ui.horizontal(|ui| {
                                ui.add_space(5.0);
                                for col in 0..cols {
                                    let idx = row * cols + col;
                                    if idx < word_count {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{}", idx + 1))
                                                    .size(10.0)
                                                    .color(egui::Color32::GRAY),
                                            );

                                            ui.add(
                                                egui::TextEdit::singleline(
                                                    &mut self.seed_words[idx].clone(),
                                                )
                                                .desired_width(word_width)
                                                .font(egui::FontId::proportional(if is_mobile {
                                                    14.0
                                                } else {
                                                    16.0
                                                }))
                                                .interactive(false),
                                            );
                                        });
                                    }
                                }
                                ui.add_space(5.0);
                            });
                            ui.add_space(5.0);
                        }

                        // Show seed password box if one was set
                        if self.seed_password.is_some() {
                            ui.add_space(spacing_md);
                            ui.separator();
                            ui.add_space(spacing_sm);

                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("Seed Password (25th Word)")
                                        .size(18.0)
                                        .strong(),
                                );
                            });
                            ui.add_space(8.0);

                            ui.horizontal(|ui| {
                                ui.add_space(5.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new("25")
                                            .size(10.0)
                                            .color(egui::Color32::GRAY),
                                    );
                                    let password_display = "★".repeat(12);
                                    ui.add(
                                        egui::TextEdit::singleline(&mut password_display.clone())
                                            .desired_width(word_width)
                                            .font(egui::FontId::proportional(if is_mobile {
                                                14.0
                                            } else {
                                                16.0
                                            }))
                                            .interactive(false),
                                    );
                                });
                                ui.label(
                                    egui::RichText::new("(Password is set)")
                                        .size(12.0)
                                        .color(egui::Color32::GRAY),
                                );
                            });
                        }

                        ui.add_space(spacing_sm);
                    });

                    ui.add_space(spacing_md);

                    // Buttons with responsive sizing
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    // Copy Button
                    let copy_btn = egui::Button::new(
                        egui::RichText::new("📋 Copy Seed Phrase")
                            .size(if is_mobile { 15.0 } else { 16.0 }),
                    )
                    .fill(egui::Color32::from_gray(60))
                    .min_size(egui::vec2(button_width, button_height - 8.0));

                    if ui.add(copy_btn).clicked() {
                        let seed_phrase = self
                            .seed_words
                            .iter()
                            .filter(|w| !w.is_empty())
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(" ");

                        ui.ctx().copy_text(seed_phrase);
                    }

                    ui.add_space(spacing_sm);

                    // Continue Button
                    let continue_btn = egui::Button::new(
                        egui::RichText::new("✓ I've Written It Down - Continue")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(50, 200, 100))
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(continue_btn).clicked() {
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

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }
}
