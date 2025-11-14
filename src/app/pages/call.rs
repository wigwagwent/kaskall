use std::sync::atomic::Ordering;

use crate::{
    RECENT_PACKETS_FEC, RECENT_PACKETS_LOST, TOTAL_PACKETS_FEC, TOTAL_PACKETS_LOST,
    TOTAL_PACKETS_RECV,
    app::{AppState, SnailCallApp},
};
use log::error;

impl SnailCallApp {
    pub fn render_snail_call(&mut self, ui: &mut egui::Ui) {
        if self.active_account.is_none() {
            error!("No active account settings found for SnailCall page");
            return;
        }

        // === STANDARD RESPONSIVE SETUP ===
        let is_mobile = ui.available_width() < 600.0;

        let spacing_lg = if is_mobile { 20.0 } else { 40.0 };
        let spacing_md = if is_mobile { 15.0 } else { 30.0 };
        let spacing_sm = if is_mobile { 10.0 } else { 20.0 };
        let side_margin = if is_mobile { 16.0 } else { 40.0 };

        let button_height = if is_mobile { 52.0 } else { 60.0 };

        // === SCROLL CONTAINER WITH SAFE AREA ===
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(spacing_lg);

                // === MAX WIDTH CONSTRAINT ===
                let max_width = if is_mobile {
                    ui.available_width() - (side_margin * 2.0)
                } else {
                    700.0_f32.min(ui.available_width() - 80.0)
                };
                ui.set_max_width(max_width);

                // === HEADER ===
                let heading_size = if is_mobile { 24.0 } else { 32.0 };
                ui.heading(egui::RichText::new("🐌 SnailCall").size(heading_size));

                ui.label(
                    egui::RichText::new("The World's Slowest Premium Network")
                        .size(if is_mobile { 14.0 } else { 16.0 })
                        .color(egui::Color32::GRAY),
                );

                ui.add_space(spacing_sm);

                ui.label(
                    egui::RichText::new(
                        "Every byte takes exactly 2.5s or so to reach exactly one other person",
                    )
                    .size(if is_mobile { 11.0 } else { 12.0 })
                    .italics()
                    .color(egui::Color32::DARK_GRAY),
                );

                // === ACCOUNT INFO ===
                ui.add_space(spacing_sm);

                ui.group(|ui| {
                    ui.set_width(max_width - 20.0);
                    ui.add_space(8.0);

                    ui.label(
                        egui::RichText::new(format!(
                            "Account: {}",
                            self.active_account
                                .as_ref()
                                .unwrap()
                                .login_settings
                                .account_name
                        ))
                        .size(if is_mobile { 11.0 } else { 12.0 })
                        .color(egui::Color32::LIGHT_BLUE),
                    );

                    ui.label(
                        egui::RichText::new(format!(
                            "Wallet: {}",
                            self.active_account
                                .as_ref()
                                .unwrap()
                                .wallet_info
                                .address
                                .to_string()
                        ))
                        .size(if is_mobile { 11.0 } else { 12.0 })
                        .color(egui::Color32::LIGHT_BLUE),
                    );

                    ui.add_space(8.0);
                });

                ui.add_space(spacing_md);

                // === CONTACTS SECTION ===
                ui.group(|ui| {
                    ui.set_width(max_width - 20.0);
                    ui.add_space(spacing_sm);

                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("📇 Contacts").size(18.0).strong());
                        ui.add_space(spacing_sm);

                        let current_wallet_address =
                            &self.active_account.as_ref().unwrap().wallet_info.address;

                        if self.in_call {
                            // Show only selected contact during call
                            if let Some(recipient_addr) = &self.recipient_address {
                                if let Some(contact) = self
                                    .active_account
                                    .as_ref()
                                    .unwrap()
                                    .contacts
                                    .entries
                                    .iter()
                                    .find(|entry| &entry.address == recipient_addr)
                                {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} Calling: {}",
                                            contact.emoji, contact.name
                                        ))
                                        .size(if is_mobile { 16.0 } else { 18.0 })
                                        .color(egui::Color32::from_rgb(100, 200, 100)),
                                    );
                                }
                            }
                        } else {
                            // Show all contacts as buttons
                            let contact_btn_width = if is_mobile {
                                ui.available_width() - 20.0
                            } else {
                                400.0_f32.min(ui.available_width() - 40.0)
                            };

                            for contact in self
                                .active_account
                                .as_ref()
                                .unwrap()
                                .contacts
                                .entries
                                .iter()
                            {
                                let is_current_user = &contact.address == current_wallet_address;
                                let is_selected =
                                    self.recipient_address.as_ref() == Some(&contact.address);

                                let button_color = if is_current_user {
                                    egui::Color32::from_rgb(80, 80, 80)
                                } else if is_selected {
                                    egui::Color32::from_rgb(70, 130, 180)
                                } else {
                                    egui::Color32::from_gray(60)
                                };

                                let text_color = if is_current_user {
                                    egui::Color32::from_rgb(140, 140, 140)
                                } else {
                                    egui::Color32::WHITE
                                };

                                let button_text = if is_current_user {
                                    format!("{} {} (You)", contact.emoji, contact.name)
                                } else {
                                    format!("{} {}", contact.emoji, contact.name)
                                };

                                let button = egui::Button::new(
                                    egui::RichText::new(button_text)
                                        .size(if is_mobile { 14.0 } else { 16.0 })
                                        .color(text_color),
                                )
                                .fill(button_color)
                                .min_size(egui::vec2(contact_btn_width, button_height - 12.0));

                                let response = ui.add_enabled(!is_current_user, button);

                                if response.clicked() && !is_current_user {
                                    if is_selected {
                                        self.recipient_address = None;
                                        self.send_alias = None;
                                        self.receive_alias = None;
                                    } else {
                                        self.recipient_address = Some(contact.address.clone());
                                        self.send_alias = Some(contact.send_alias.clone());
                                        self.receive_alias = Some(contact.receive_alias.clone());
                                    }
                                }

                                ui.add_space(5.0);
                            }

                            // === ADD CONTACT BUTTON ===
                            ui.add_space(spacing_sm);

                            let add_contact_button = egui::Button::new(
                                egui::RichText::new("➕ Add Contact")
                                    .size(if is_mobile { 14.0 } else { 16.0 })
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(50, 150, 200))
                            .min_size(egui::vec2(contact_btn_width, button_height - 12.0));

                            if ui.add(add_contact_button).clicked() {
                                self.app_state = AppState::AddContact;
                            }
                        }
                    });

                    ui.add_space(spacing_sm);
                });

                ui.add_space(spacing_md);

                // === PACKETS IN FLIGHT ===
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&self.packets_in_flight)
                            .size(if is_mobile { 20.0 } else { 24.0 })
                            .color(egui::Color32::from_rgb(100, 200, 100)),
                    );
                    ui.label(
                        egui::RichText::new("packets in flight")
                            .size(if is_mobile { 12.0 } else { 14.0 })
                            .color(egui::Color32::GRAY),
                    );
                });

                ui.add_space(spacing_md);

                // === CALL BUTTON ===
                let button_text = if self.in_call {
                    "🔴 End Call"
                } else {
                    "📞 Start Call"
                };

                let button_color = if self.in_call {
                    egui::Color32::from_rgb(200, 50, 50)
                } else if self.recipient_address.is_some() {
                    egui::Color32::from_rgb(50, 200, 100)
                } else {
                    egui::Color32::from_rgb(120, 120, 120)
                };

                let call_button = egui::Button::new(
                    egui::RichText::new(button_text)
                        .size(if is_mobile { 16.0 } else { 18.0 })
                        .color(egui::Color32::WHITE),
                )
                .fill(button_color)
                .min_size(egui::vec2(max_width, button_height));

                let button_response = ui.add_enabled(
                    self.in_call || self.recipient_address.is_some(),
                    call_button,
                );

                if button_response.clicked() {
                    if self.in_call {
                        self.end_call();
                    } else {
                        self.start_call();
                    }
                }

                if !self.in_call && self.recipient_address.is_none() {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Select a contact to start a call")
                            .size(if is_mobile { 11.0 } else { 12.0 })
                            .color(egui::Color32::GRAY)
                            .italics(),
                    );
                }

                // === STATS PANEL (IN CALL) ===
                if self.in_call {
                    ui.add_space(spacing_md);

                    ui.group(|ui| {
                        ui.set_width(max_width - 20.0);
                        ui.add_space(spacing_sm);

                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("📊 Live Metrics").size(18.0).strong());
                            ui.add_space(spacing_sm);

                            let grid_spacing = if is_mobile { 20.0 } else { 40.0 };
                            let label_size = if is_mobile { 13.0 } else { 14.0 };
                            let value_size = if is_mobile { 13.0 } else { 14.0 };

                            egui::Grid::new("stats_grid")
                                .num_columns(2)
                                .spacing([grid_spacing, spacing_sm / 2.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("Bitrate:").size(label_size).strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.2} kb/s",
                                            self.current_kbps
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Total Data:")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("{:.2} KB", self.total_kb))
                                            .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Cost:").size(label_size).strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.6} KAS/min (${:.4}/min)",
                                            self.cost_per_min,
                                            self.cost_per_min * 0.15
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Total Cost:")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.6} KAS (${:.4})",
                                            self.total_cost,
                                            self.total_cost * 0.15
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Packet Loss:")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    let loss_color = if self.loss_pct > 5.0 {
                                        egui::Color32::RED
                                    } else if self.loss_pct > 2.0 {
                                        egui::Color32::YELLOW
                                    } else {
                                        egui::Color32::GREEN
                                    };
                                    ui.label(
                                        egui::RichText::new(format!("{:.2}%", self.loss_pct))
                                            .size(value_size)
                                            .color(loss_color),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Packets (Total):")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}",
                                            TOTAL_PACKETS_RECV.load(Ordering::Relaxed)
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("Lost (Recent):")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} / {}",
                                            RECENT_PACKETS_LOST.load(Ordering::Relaxed),
                                            TOTAL_PACKETS_LOST.load(Ordering::Relaxed)
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();

                                    ui.label(
                                        egui::RichText::new("FEC Recovered:")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} / {}",
                                            RECENT_PACKETS_FEC.load(Ordering::Relaxed),
                                            TOTAL_PACKETS_FEC.load(Ordering::Relaxed)
                                        ))
                                        .size(value_size),
                                    );
                                    ui.end_row();
                                });

                            if let Some(start) = self.call_start {
                                let elapsed = start.elapsed();
                                ui.add_space(spacing_sm);
                                ui.separator();
                                ui.add_space(spacing_sm / 2.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("Call Duration:")
                                            .size(label_size)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:02}:{:02}:{:02}",
                                            elapsed.as_secs() / 3600,
                                            (elapsed.as_secs() % 3600) / 60,
                                            elapsed.as_secs() % 60
                                        ))
                                        .size(value_size),
                                    );
                                });
                            }
                        });

                        ui.add_space(spacing_sm);
                    });
                }

                ui.add_space(spacing_md);

                // === FOOTER ===
                ui.separator();
                ui.add_space(spacing_sm);

                ui.label(
                    egui::RichText::new("International roaming at $0.003 per minute")
                        .size(if is_mobile { 10.0 } else { 11.0 })
                        .italics()
                        .color(egui::Color32::DARK_GRAY),
                );
                ui.label(
                    egui::RichText::new("Because latency, not price, is the luxury™")
                        .size(if is_mobile { 10.0 } else { 11.0 })
                        .italics()
                        .color(egui::Color32::DARK_GRAY),
                );

                ui.add_space(spacing_sm);

                // Logout button
                let logout_button =
                    egui::Button::new(egui::RichText::new("🚪 Logout").size(if is_mobile {
                        14.0
                    } else {
                        15.0
                    }))
                    .fill(egui::Color32::from_gray(60))
                    .min_size(egui::vec2(max_width, button_height - 10.0));

                if ui.add(logout_button).clicked() {
                    if self.in_call {
                        self.end_call();
                    }
                    self.lock_account();
                }

                ui.add_space(spacing_sm);
            });
        });
    }
}
