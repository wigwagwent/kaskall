use crate::app::{AppState, SnailCallApp, features::account_settings::ContactEntry};
use kaspa_addresses::Address;

const CONTACT_EMOJI: [&str; 25] = [
    "🐨", "🐸", "🐝", "🐔", "🐍", "🐼", "🐯", "🐢", "🐮", "🐷", "🐹", "🐰", "🐻", "🐶", "🐱", "🐘",
    "🐎", "🐑", "🐧", "🐒", "🐙", "🐗", "🐠", "🐬", "🐊",
];

impl SnailCallApp {
    pub fn render_add_contact(&mut self, ui: &mut egui::Ui) {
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
                        ui.heading(egui::RichText::new("➕ Add New Contact").size(heading_size));

                        // Push cancel button to the right
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(egui::RichText::new("❌").size(24.0)).clicked() {
                                self.app_state = AppState::SnailCall;
                            }
                        });
                    });

                    ui.add_space(spacing_md);

                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        // Emoji Selector
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Select Icon").size(18.0).strong());
                            ui.add_space(12.0);

                            // Current selected emoji display
                            let selected_emoji = &CONTACT_EMOJI[self.add_contact_emoji_index];
                            ui.label(egui::RichText::new(*selected_emoji).size(if is_mobile {
                                48.0
                            } else {
                                64.0
                            }));

                            ui.add_space(12.0);

                            // Emoji slider
                            let slider_width = ui.available_width() - 80.0;

                            ui.horizontal(|ui| {
                                ui.add_space(40.0);

                                ui.style_mut().spacing.slider_width = slider_width;
                                ui.style_mut().spacing.slider_rail_height = 20.0;
                                ui.style_mut().spacing.interact_size.y = 30.0;

                                let slider = egui::Slider::new(
                                    &mut self.add_contact_emoji_index,
                                    0..=(CONTACT_EMOJI.len() - 1),
                                )
                                .show_value(false);

                                ui.add(slider);

                                ui.add_space(40.0);
                            });

                            ui.add_space(10.0);

                            // Show 5 emojis around current selection
                            ui.horizontal(|ui| {
                                let label_width = (ui.available_width() - 40.0) / 5.0;

                                ui.add_space(20.0);

                                for i in 0..5 {
                                    let offset = i as i32 - 2;
                                    let idx = (self.add_contact_emoji_index as i32 + offset)
                                        .rem_euclid(CONTACT_EMOJI.len() as i32)
                                        as usize;

                                    ui.vertical(|ui| {
                                        ui.set_width(label_width);
                                        ui.with_layout(
                                            egui::Layout::top_down(egui::Align::Center),
                                            |ui| {
                                                let is_selected = offset == 0;
                                                let emoji_text = egui::RichText::new(
                                                    CONTACT_EMOJI[idx],
                                                )
                                                .size(if is_selected {
                                                    if is_mobile { 28.0 } else { 32.0 }
                                                } else {
                                                    if is_mobile { 20.0 } else { 24.0 }
                                                });

                                                ui.label(emoji_text);
                                            },
                                        );
                                    });
                                }

                                ui.add_space(20.0);
                            });
                        });

                        ui.add_space(spacing_md);
                        ui.separator();
                        ui.add_space(spacing_md);

                        // Contact Name
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Contact Name").size(18.0).strong());
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let text_edit = egui::TextEdit::singleline(&mut self.add_contact_name)
                                .desired_width(text_width)
                                .font(egui::FontId::proportional(18.0))
                                .hint_text("e.g., Alice");

                            ui.add(text_edit);

                            if self.add_contact_name.is_empty() && self.add_contact_show_errors {
                                ui.add_space(4.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    egui::RichText::new("⚠ Name is required").size(13.0),
                                );
                            }
                        });

                        ui.add_space(spacing_md);

                        // Wallet Address
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Wallet Address").size(18.0).strong());
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let text_edit =
                                egui::TextEdit::singleline(&mut self.add_contact_address)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(if is_mobile {
                                        14.0
                                    } else {
                                        16.0
                                    }))
                                    .hint_text("kaspa:qq...");

                            ui.add(text_edit);

                            if self.add_contact_show_errors {
                                if self.add_contact_address.is_empty() {
                                    ui.add_space(4.0);
                                    ui.colored_label(
                                        egui::Color32::from_rgb(220, 50, 50),
                                        egui::RichText::new("⚠ Address is required").size(13.0),
                                    );
                                } else if Address::try_from(self.add_contact_address.clone())
                                    .is_err()
                                {
                                    ui.add_space(4.0);
                                    ui.colored_label(
                                        egui::Color32::from_rgb(220, 50, 50),
                                        egui::RichText::new("⚠ Invalid Kaspa address").size(13.0),
                                    );
                                }
                            }
                        });

                        ui.add_space(spacing_md);

                        // Send Alias
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Send Alias").size(18.0).strong());
                            ui.label(
                                egui::RichText::new(
                                    "Identifier for sending messages to this contact",
                                )
                                .size(12.0)
                                .color(egui::Color32::GRAY),
                            );
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let text_edit =
                                egui::TextEdit::singleline(&mut self.add_contact_send_alias)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(16.0))
                                    .hint_text("e.g., abcdef123456");

                            ui.add(text_edit);

                            if self.add_contact_send_alias.is_empty()
                                && self.add_contact_show_errors
                            {
                                ui.add_space(4.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    egui::RichText::new("⚠ Send alias is required").size(13.0),
                                );
                            }
                        });

                        ui.add_space(spacing_md);

                        // Receive Alias
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Receive Alias").size(18.0).strong());
                            ui.label(
                                egui::RichText::new(
                                    "Identifier for receiving messages from this contact",
                                )
                                .size(12.0)
                                .color(egui::Color32::GRAY),
                            );
                            ui.add_space(8.0);

                            let text_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            let text_edit =
                                egui::TextEdit::singleline(&mut self.add_contact_receive_alias)
                                    .desired_width(text_width)
                                    .font(egui::FontId::proportional(16.0))
                                    .hint_text("e.g., 098765432101");

                            ui.add(text_edit);

                            if self.add_contact_receive_alias.is_empty()
                                && self.add_contact_show_errors
                            {
                                ui.add_space(4.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    egui::RichText::new("⚠ Receive alias is required").size(13.0),
                                );
                            }
                        });

                        ui.add_space(spacing_sm);
                    });

                    ui.add_space(spacing_sm);

                    // Buttons
                    let button_width = max_width;
                    let button_height = if is_mobile { 52.0 } else { 56.0 };

                    let is_valid = self.validate_add_contact();

                    // Save Contact Button
                    let save_button = egui::Button::new(
                        egui::RichText::new("💾 Save Contact")
                            .size(if is_mobile { 16.0 } else { 18.0 })
                            .color(egui::Color32::WHITE),
                    )
                    .fill(if is_valid {
                        egui::Color32::from_rgb(50, 200, 100)
                    } else {
                        egui::Color32::from_rgb(120, 120, 120)
                    })
                    .min_size(egui::vec2(button_width, button_height));

                    if ui.add(save_button).clicked() {
                        if !is_valid {
                            self.add_contact_show_errors = true;
                        } else {
                            self.save_new_contact();
                        }
                    }

                    ui.add_space(15.0);

                    // Cancel Button
                    let cancel_button = egui::Button::new(
                        egui::RichText::new("← Back to SnailCall").size(if is_mobile {
                            15.0
                        } else {
                            16.0
                        }),
                    )
                    .fill(egui::Color32::from_gray(60))
                    .min_size(egui::vec2(button_width, button_height - 10.0));

                    if ui.add(cancel_button).clicked() {
                        self.reset_add_contact_form();
                        self.app_state = AppState::SnailCall;
                    }

                    ui.add_space(spacing_sm);
                });
            });

        #[cfg(target_os = "android")]
        self.keyboard.show(ui.ctx());
    }

    fn validate_add_contact(&self) -> bool {
        !self.add_contact_name.is_empty()
            && !self.add_contact_address.is_empty()
            && Address::try_from(self.add_contact_address.clone()).is_ok()
            && !self.add_contact_send_alias.is_empty()
            && !self.add_contact_receive_alias.is_empty()
    }

    fn save_new_contact(&mut self) {
        if let Some(active_account) = &mut self.active_account {
            let new_contact = ContactEntry {
                emoji: CONTACT_EMOJI[self.add_contact_emoji_index].to_string(),
                name: self.add_contact_name.clone(),
                address: Address::try_from(self.add_contact_address.clone()).unwrap(),
                send_alias: self.add_contact_send_alias.clone(),
                receive_alias: self.add_contact_receive_alias.clone(),
            };

            active_account.contacts.entries.push(new_contact);

            // Save to storage
            self.try_update_account();

            self.reset_add_contact_form();
            self.app_state = AppState::SnailCall;
        }
    }

    fn reset_add_contact_form(&mut self) {
        self.add_contact_emoji_index = 0;
        self.add_contact_name.clear();
        self.add_contact_address.clear();
        self.add_contact_send_alias.clear();
        self.add_contact_receive_alias.clear();
        self.add_contact_show_errors = false;
    }
}
