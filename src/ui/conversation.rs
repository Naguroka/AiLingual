use crate::app::{ConversationMessage, MessageRole};
use egui::{Color32, RichText, ScrollArea};

pub struct ConversationView {
    auto_scroll: bool,
}

impl ConversationView {
    pub fn new() -> Self {
        Self { auto_scroll: true }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, messages: &[ConversationMessage]) {
        let available_height = ui.available_height() - 150.0;

        egui::Frame::none()
            .fill(Color32::from_gray(240))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(available_height)
                    .stick_to_bottom(self.auto_scroll)
                    .show(ui, |ui| {
                        if messages.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(50.0);
                                ui.label(
                                    RichText::new("Start speaking to begin conversation...")
                                        .size(16.0)
                                        .color(Color32::GRAY),
                                );
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("Speak in Japanese or English")
                                        .size(14.0)
                                        .color(Color32::DARK_GRAY),
                                );
                            });
                        } else {
                            for message in messages {
                                self.render_message(ui, message);
                                ui.add_space(8.0);
                            }
                        }
                    });
            });
    }

    fn render_message(&self, ui: &mut egui::Ui, message: &ConversationMessage) {
        let (icon, color, align_right) = match message.role {
            MessageRole::User => ("🧑", Color32::from_rgb(70, 130, 180), true),
            MessageRole::Assistant => ("🤖", Color32::from_rgb(100, 180, 100), false),
            MessageRole::System => ("ℹ️", Color32::GRAY, false),
        };

        ui.horizontal(|ui| {
            if align_right {
                ui.add_space(ui.available_width() * 0.2);
            }

            egui::Frame::none()
                .fill(color.linear_multiply(0.15))
                .inner_margin(egui::Margin::same(12.0))
                .rounding(8.0)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(icon).size(16.0));
                            ui.label(
                                RichText::new(match message.role {
                                    MessageRole::User => "You",
                                    MessageRole::Assistant => "AI",
                                    MessageRole::System => "System",
                                })
                                .strong()
                                .color(color),
                            );
                            ui.label(
                                RichText::new(format!("({})", message.language))
                                    .size(12.0)
                                    .color(Color32::DARK_GRAY),
                            );
                        });

                        ui.add_space(4.0);

                        ui.label(RichText::new(&message.content).size(14.0));
                    });
                });

            if !align_right {
                ui.add_space(ui.available_width() * 0.2);
            }
        });
    }
}

impl Default for ConversationView {
    fn default() -> Self {
        Self::new()
    }
}
