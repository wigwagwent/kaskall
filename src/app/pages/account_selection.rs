use crate::app::{AppState, SnailCallApp};

impl SnailCallApp {
    pub fn render_account_selection(&mut self, ui: &mut egui::Ui) {
        let is_mobile = ui.available_width() < 600.0;

        // Responsive spacing
        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(spacing_lg);

                // Main content width
                let max_width = if is_mobile {
                    ui.available_width() - (side_margin * 2.0)
                } else {
                    700.0_f32.min(ui.available_width() - 80.0)
                };
                ui.set_max_width(max_width);

                // App branding header
                let heading_size = if is_mobile { 32.0 } else { 40.0 };
                ui.heading(egui::RichText::new("🐌 SnailCall").size(heading_size));

                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new("Select or Create Account")
                        .size(if is_mobile { 16.0 } else { 20.0 })
                        .color(egui::Color32::GRAY),
                );

                ui.add_space(spacing_lg);

                // Existing accounts section
                ui.group(|ui| {
                    ui.set_width(max_width - 20.0);
                    ui.add_space(spacing_sm);

                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Existing Accounts").size(18.0).strong());
                        ui.add_space(spacing_sm);

                        if self.available_accounts.is_empty() {
                            ui.label(
                                egui::RichText::new(
                                    "No accounts found. Create one to get started.",
                                )
                                .size(15.0)
                                .color(egui::Color32::GRAY),
                            );
                        } else {
                            // Account button width
                            let account_btn_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };
                            let account_btn_height = if is_mobile { 52.0 } else { 56.0 };

                            for account in &self.available_accounts.clone() {
                                let account_btn =
                                    egui::Button::new(
                                        egui::RichText::new(
                                            account.strip_prefix("account_").unwrap_or(account),
                                        )
                                        .size(if is_mobile { 16.0 } else { 18.0 }),
                                    )
                                    .fill(egui::Color32::from_gray(60))
                                    .min_size(egui::vec2(account_btn_width, account_btn_height));

                                if ui.add(account_btn).clicked() {
                                    self.selected_account = Some(account.clone());
                                    self.password_input.clear();
                                    self.password_error = None;
                                    self.app_state = AppState::PasswordEntry;
                                }

                                ui.add_space(10.0);
                            }
                        }
                    });

                    ui.add_space(spacing_sm);
                });

                ui.add_space(spacing_md);

                // Create new account button
                let button_width = max_width;
                let button_height = if is_mobile { 52.0 } else { 56.0 };

                let create_button = egui::Button::new(
                    egui::RichText::new("➕ Create New Account")
                        .size(if is_mobile { 16.0 } else { 18.0 })
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(50, 200, 100))
                .min_size(egui::vec2(button_width, button_height));

                if ui.add(create_button).clicked() {
                    self.seed_words = [(); 24].map(|_| String::new());
                    self.create_account = Default::default();
                    self.create_account_error = None;
                    self.app_state = AppState::CreateAccount;
                }

                ui.add_space(spacing_sm);
            });
        });
    }
}
