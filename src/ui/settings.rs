use crate::config::Config;
use crate::audio::{AudioCapture, AudioPlayback};
use egui::Slider;

pub struct SettingsPanel {
    available_input_devices: Vec<String>,
    available_output_devices: Vec<String>,
}

impl SettingsPanel {
    pub fn new() -> Self {
        let available_input_devices = AudioCapture::list_devices().unwrap_or_default();
        let available_output_devices = AudioPlayback::list_devices().unwrap_or_default();

        Self {
            available_input_devices,
            available_output_devices,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, config: &mut Config) {
        ui.heading("Settings");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.collapsing("Voice Activity Detection", |ui| {
                ui.horizontal(|ui| {
                    ui.label("VAD Threshold:");
                    ui.add(Slider::new(&mut config.vad_threshold, 0.0..=1.0).text("sensitivity"));
                });
                ui.label("Higher = more sensitive to speech");

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Silence Duration:");
                    ui.add(Slider::new(&mut config.silence_duration_ms, 300..=2000).text("ms"));
                });
                ui.label("How long to wait after speech stops");
            });

            ui.add_space(12.0);

            ui.collapsing("Audio Devices", |ui| {
                ui.label("Input Device:");
                let current_input = config.input_device.clone().unwrap_or_else(|| "Default".to_string());
                egui::ComboBox::from_id_source("input_device")
                    .selected_text(&current_input)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(config.input_device.is_none(), "Default").clicked() {
                            config.input_device = None;
                        }
                        for device in &self.available_input_devices {
                            let selected = config.input_device.as_ref() == Some(device);
                            if ui.selectable_label(selected, device).clicked() {
                                config.input_device = Some(device.clone());
                            }
                        }
                    });

                ui.add_space(8.0);

                ui.label("Output Device:");
                let current_output = config.output_device.clone().unwrap_or_else(|| "Default".to_string());
                egui::ComboBox::from_id_source("output_device")
                    .selected_text(&current_output)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(config.output_device.is_none(), "Default").clicked() {
                            config.output_device = None;
                        }
                        for device in &self.available_output_devices {
                            let selected = config.output_device.as_ref() == Some(device);
                            if ui.selectable_label(selected, device).clicked() {
                                config.output_device = Some(device.clone());
                            }
                        }
                    });
            });

            ui.add_space(12.0);

            ui.collapsing("AI Models", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Ollama URL:");
                    ui.text_edit_singleline(&mut config.ollama_url);
                });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("LLM Model:");
                    ui.text_edit_singleline(&mut config.llm_model);
                });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("TTS Server URL:");
                    ui.text_edit_singleline(&mut config.tts_server_url);
                });

                ui.add_space(8.0);

                ui.label("Voice Preference:");
                egui::ComboBox::from_id_source("voice_preference")
                    .selected_text(&config.preferred_voice)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(config.preferred_voice == "female", "Female").clicked() {
                            config.preferred_voice = "female".to_string();
                        }
                        if ui.selectable_label(config.preferred_voice == "male", "Male").clicked() {
                            config.preferred_voice = "male".to_string();
                        }
                    });
                ui.label("Choose between female or male voice for AI responses");

                ui.add_space(8.0);

                // Whisper model configuration removed - using STT server now
            });

            ui.add_space(12.0);

            ui.collapsing("Display", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Conversation History Length:");
                    ui.add(Slider::new(&mut config.conversation_history_length, 10..=200));
                });

                ui.add_space(8.0);

                ui.checkbox(&mut config.show_timestamps, "Show timestamps");
            });

            ui.add_space(12.0);

            if ui.button("Refresh Audio Devices").clicked() {
                self.available_input_devices = AudioCapture::list_devices().unwrap_or_default();
                self.available_output_devices = AudioPlayback::list_devices().unwrap_or_default();
            }
        });
    }
}

impl Default for SettingsPanel {
    fn default() -> Self {
        Self::new()
    }
}
