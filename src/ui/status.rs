use crate::app::AppState;
use egui::{Color32, RichText};

pub struct StatusBar {}

impl StatusBar {
    pub fn new() -> Self {
        Self {}
    }

    pub fn show(&self, ui: &mut egui::Ui, state: &AppState, mic_level: f32) {
        egui::Frame::none()
            .fill(Color32::from_gray(230))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (icon, text, color) = match state {
                        AppState::Listening => ("🎤", "Listening...", Color32::from_rgb(100, 149, 237)),
                        AppState::Recording => ("🔴", "Recording...", Color32::from_rgb(220, 20, 60)),
                        AppState::Processing => ("⏳", "Processing...", Color32::from_rgb(255, 165, 0)),
                        AppState::Speaking => ("🔊", "Speaking...", Color32::from_rgb(34, 139, 34)),
                        AppState::Error(e) => ("⚠️", e.as_str(), Color32::RED),
                    };

                    ui.label(RichText::new(icon).size(20.0));
                    ui.label(RichText::new(text).size(16.0).color(color).strong());

                    // Animated indicator for active states
                    match state {
                        AppState::Listening | AppState::Recording | AppState::Processing | AppState::Speaking => {
                            ui.spinner();
                        }
                        _ => {}
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Mic level indicator
                        if matches!(state, AppState::Listening | AppState::Recording) {
                            let level_bars = (mic_level * 10.0) as i32;
                            let mut bar_text = String::new();
                            for i in 0..10 {
                                if i < level_bars {
                                    bar_text.push('█');
                                } else {
                                    bar_text.push('░');
                                }
                            }
                            ui.label(RichText::new(bar_text).color(Color32::from_rgb(100, 149, 237)));
                        }
                    });
                });
            });
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}
