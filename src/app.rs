use anyhow::Result;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex as TokioMutex;

use crate::audio::{AudioCapture, AudioPlayback, VoiceActivityDetector};
use crate::ai::{SpeechToText, LanguageModel, TextToSpeech, Message};
use crate::config::Config;
use crate::ui::{ConversationView, StatusBar, SettingsPanel};

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Listening,
    Recording,
    Processing,
    Speaking,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ConversationMessage {
    pub role: MessageRole,
    pub content: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

pub struct AiLingualApp {
    config: Config,
    state: AppState,
    conversation: Vec<ConversationMessage>,

    // Audio components
    audio_capture: Option<Arc<Mutex<AudioCapture>>>,
    audio_playback: Option<Arc<Mutex<AudioPlayback>>>,
    vad: Option<Arc<Mutex<VoiceActivityDetector>>>,

    // AI components
    stt: Option<Arc<TokioMutex<SpeechToText>>>,
    llm: Option<Arc<TokioMutex<LanguageModel>>>,
    tts: Option<Arc<TokioMutex<TextToSpeech>>>,

    // UI state
    mic_level: f32,
    speaker_volume: f32,
    show_settings: bool,
    error_message: Option<String>,
    available_input_devices: Vec<String>,
    selected_input_device: Option<String>,
    selected_voice: String,
    is_recording: bool,
    recording_start: Option<Instant>,
    recorded_samples: Vec<f32>,
    speech_detected: bool,
    silence_start: Option<Instant>,

    // Async runtime
    runtime: tokio::runtime::Runtime,

    // UI components
    conversation_view: ConversationView,
    status_bar: StatusBar,
    settings_panel: SettingsPanel,
}

impl AiLingualApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load().unwrap_or_default();

        // Configure fonts for Japanese/CJK support
        let mut fonts = egui::FontDefinitions::default();

        // Add Noto Sans CJK for Japanese support
        if let Ok(font_data) = std::fs::read("assets/fonts/NotoSansCJK-Regular.ttf") {
            fonts.font_data.insert(
                "noto_sans_cjk".to_owned(),
                egui::FontData::from_owned(font_data),
            );

            fonts.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "noto_sans_cjk".to_owned());
        }

        cc.egui_ctx.set_fonts(fonts);

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create async runtime");

        let available_input_devices = AudioCapture::list_devices().unwrap_or_default();
        let selected_input_device = config.input_device.clone();
        let selected_voice = config.preferred_voice.clone();

        let mut app = Self {
            config,
            state: AppState::Listening,
            conversation: Vec::new(),
            audio_capture: None,
            audio_playback: None,
            vad: None,
            stt: None,
            llm: None,
            tts: None,
            mic_level: 0.0,
            speaker_volume: 0.7,
            show_settings: false,
            error_message: None,
            available_input_devices,
            selected_input_device,
            selected_voice,
            is_recording: false,
            recording_start: None,
            recorded_samples: Vec::new(),
            speech_detected: false,
            silence_start: None,
            runtime,
            conversation_view: ConversationView::new(),
            status_bar: StatusBar::new(),
            settings_panel: SettingsPanel::new(),
        };

        // Initialize components asynchronously
        app.initialize_components();

        app
    }

    fn initialize_components(&mut self) {
        tracing::info!("Initializing AiLingual components...");

        // Initialize audio capture
        match AudioCapture::new(self.config.input_device.as_deref()) {
            Ok(mut capture) => {
                if let Err(e) = capture.start() {
                    tracing::error!("Failed to start audio capture: {}", e);
                    self.error_message = Some(format!("Mic error: {}", e));
                } else {
                    tracing::info!("Audio capture started successfully");
                    self.audio_capture = Some(Arc::new(Mutex::new(capture)));
                }
            }
            Err(e) => {
                tracing::error!("Failed to create audio capture: {}", e);
                self.error_message = Some(format!("Failed to initialize microphone: {}", e));
            }
        }

        // Initialize audio playback
        match AudioPlayback::new(self.config.output_device.as_deref()) {
            Ok(playback) => {
                tracing::info!("Audio playback initialized");
                self.audio_playback = Some(Arc::new(Mutex::new(playback)));
            }
            Err(e) => {
                tracing::error!("Failed to create audio playback: {}", e);
            }
        }

        // Initialize AI components
        self.stt = Some(Arc::new(TokioMutex::new(
            SpeechToText::new(self.config.stt_server_url.clone()).unwrap()
        )));

        self.llm = Some(Arc::new(TokioMutex::new(
            LanguageModel::new(self.config.ollama_url.clone(), self.config.llm_model.clone())
        )));

        let mut tts = TextToSpeech::new(self.config.tts_server_url.clone());
        tts.set_voice(&self.config.preferred_voice);
        self.tts = Some(Arc::new(TokioMutex::new(tts)));

        self.vad = Some(Arc::new(Mutex::new(
            VoiceActivityDetector::new(
                self.config.vad_server_url.clone(),
                self.config.vad_threshold,
                self.config.sample_rate
            ).unwrap()
        )));

        tracing::info!("All components initialized");
    }

    fn process_recorded_audio(&mut self) {
        let samples = self.recorded_samples.clone();
        let stt = self.stt.clone();
        let llm = self.llm.clone();
        let tts = self.tts.clone();
        let playback = self.audio_playback.clone();

        tracing::info!("Processing {} samples", samples.len());
        self.state = AppState::Processing;

        let stt_clone = stt.clone();
        let llm_clone = llm.clone();
        let tts_clone = tts.clone();
        let playback_clone = playback.clone();

        self.runtime.spawn(async move {
            // Step 1: Speech-to-Text
            tracing::info!("[1/4] Transcribing speech...");
            let user_text = {
                let stt_opt = stt_clone.as_ref();
                if stt_opt.is_none() {
                    tracing::error!("STT not available");
                    return;
                }

                let stt = stt_opt.unwrap().lock().await;
                let result = stt.transcribe(&samples).await;

                match result {
                    Ok(result) => {
                        let text = result.text.trim().to_string();
                        if text.is_empty() {
                            tracing::warn!("No speech detected in audio");
                            return;
                        }
                        text
                    }
                    Err(e) => {
                        tracing::error!("STT error: {}", e);
                        return;
                    }
                }
            };

            tracing::info!("User said: {}", user_text);

            // Step 2: Generate LLM response
            tracing::info!("[2/4] Generating AI response...");
            let assistant_response = {
                let llm_opt = llm_clone.as_ref();
                if llm_opt.is_none() {
                    tracing::error!("LLM not available");
                    return;
                }

                let messages = vec![
                    Message {
                        role: "user".to_string(),
                        content: user_text.clone(),
                    }
                ];

                let llm = llm_opt.unwrap().lock().await;
                let result = llm.chat(&messages).await;

                match result {
                    Ok(response) => response,
                    Err(e) => {
                        tracing::error!("LLM error: {}", e);
                        return;
                    }
                }
            };

            tracing::info!("AI responded: {}", assistant_response);

            // Step 3: Text-to-Speech
            tracing::info!("[3/4] Synthesizing speech...");
            let audio_data = {
                let tts_opt = tts_clone.as_ref();
                if tts_opt.is_none() {
                    tracing::error!("TTS not available");
                    return;
                }

                // Detect language (simple heuristic)
                let lang = if assistant_response.chars().any(|c| c as u32 > 0x3000) {
                    "ja"
                } else {
                    "en"
                };

                let tts = tts_opt.unwrap().lock().await;
                let result = tts.synthesize(&assistant_response, lang).await;

                match result {
                    Ok(data) => data,
                    Err(e) => {
                        tracing::error!("TTS error: {}", e);
                        return;
                    }
                }
            };

            tracing::info!("Synthesized {} bytes of audio", audio_data.len());

            // Step 4: Play audio
            tracing::info!("[4/4] Playing response...");
            {
                let playback = playback_clone.as_ref()
                    .and_then(|p| p.lock().ok());

                if let Some(playback) = playback {
                    if let Err(e) = playback.play_wav(&audio_data) {
                        tracing::error!("Failed to play audio: {}", e);
                    }
                } else {
                    tracing::error!("Playback not available or failed to lock");
                }
            }

            tracing::info!("Processing complete");
        });
    }
}

impl eframe::App for AiLingualApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update mic level from audio capture
        if let Some(capture) = &self.audio_capture {
            if let Ok(capture) = capture.lock() {
                self.mic_level = capture.get_level();
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Main conversation area
            ui.vertical(|ui| {
                ui.heading("AiLingual");
                ui.separator();

                // Conversation display
                self.conversation_view.show(ui, &self.conversation);

                ui.separator();

                // Status bar
                self.status_bar.show(ui, &self.state, self.mic_level);

                ui.separator();

                // Controls
                ui.horizontal(|ui| {
                    ui.label("Microphone:");
                    let current_mic = self.selected_input_device.clone().unwrap_or_else(|| "Default".to_string());
                    egui::ComboBox::from_id_source("microphone")
                        .selected_text(&current_mic)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(self.selected_input_device.is_none(), "Default").clicked() {
                                self.selected_input_device = None;
                                self.config.input_device = None;
                                tracing::info!("Microphone changed to: Default");
                            }
                            for device in &self.available_input_devices.clone() {
                                let selected = self.selected_input_device.as_ref() == Some(device);
                                if ui.selectable_label(selected, device).clicked() {
                                    self.selected_input_device = Some(device.clone());
                                    self.config.input_device = Some(device.clone());
                                    tracing::info!("Microphone changed to: {}", device);
                                }
                            }
                        });

                    ui.separator();

                    ui.label("Voice:");
                    egui::ComboBox::from_id_source("voice")
                        .selected_text(&self.selected_voice)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(self.selected_voice == "female", "Female").clicked() {
                                self.selected_voice = "female".to_string();
                                self.config.preferred_voice = "female".to_string();
                                if let Some(tts) = &self.tts {
                                    if let Ok(mut tts) = tts.try_lock() {
                                        tts.set_voice("female");
                                    }
                                }
                                tracing::info!("Voice changed to: Female");
                            }
                            if ui.selectable_label(self.selected_voice == "male", "Male").clicked() {
                                self.selected_voice = "male".to_string();
                                self.config.preferred_voice = "male".to_string();
                                if let Some(tts) = &self.tts {
                                    if let Ok(mut tts) = tts.try_lock() {
                                        tts.set_voice("male");
                                    }
                                }
                                tracing::info!("Voice changed to: Male");
                            }
                        });

                    ui.separator();

                    // VAD Status indicator
                    let status_text = if self.is_recording {
                        "🎤 Recording..."
                    } else if self.speech_detected {
                        "👂 Listening..."
                    } else {
                        "⏸ Ready"
                    };

                    let status_color = if self.is_recording {
                        egui::Color32::RED
                    } else if self.speech_detected {
                        egui::Color32::GREEN
                    } else {
                        egui::Color32::GRAY
                    };

                    ui.colored_label(status_color, status_text);
                });

                ui.separator();

                // VAD-based continuous recording
                // First, get the samples (release the lock immediately)
                let samples_opt = if let Some(capture) = &self.audio_capture {
                    if let Ok(capture) = capture.lock() {
                        let available = capture.available_samples();
                        if available > 0 {
                            Some(capture.read_samples(available))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                // Now process the samples without holding the lock
                if let Some(samples) = samples_opt {
                    // Check VAD using local energy-based detection
                    // Calculate RMS energy for this chunk
                    let sum: f32 = samples.iter().map(|&s| s * s).sum();
                    let rms = (sum / samples.len() as f32).sqrt();

                    // Simple energy-based VAD: speech detected if RMS > threshold
                    let is_speech = rms > self.config.vad_threshold;

                    if is_speech && !self.is_recording {
                        // Start recording
                        self.is_recording = true;
                        self.speech_detected = true;
                        self.recording_start = Some(Instant::now());
                        self.recorded_samples.clear();
                        self.recorded_samples.extend(&samples);
                        self.silence_start = None;
                        self.state = AppState::Recording;
                        tracing::info!("VAD: Speech detected (RMS: {:.3}), started recording", rms);
                    } else if is_speech && self.is_recording {
                        // Continue recording
                        self.recorded_samples.extend(&samples);
                        self.silence_start = None;
                    } else if !is_speech && self.is_recording {
                        // Silence detected
                        self.recorded_samples.extend(&samples);

                        if self.silence_start.is_none() {
                            self.silence_start = Some(Instant::now());
                        }

                        // Check if silence duration exceeded
                        if let Some(silence_start) = self.silence_start {
                            let silence_duration = silence_start.elapsed();
                            if silence_duration.as_millis() > self.config.silence_duration_ms as u128 {
                                // Stop recording and process
                                self.is_recording = false;
                                self.speech_detected = false;
                                self.silence_start = None;

                                let duration = self.recording_start.map(|s| s.elapsed()).unwrap_or(Duration::ZERO);
                                tracing::info!("VAD: Silence detected after {:?}, processing audio", duration);

                                if !self.recorded_samples.is_empty() {
                                    self.process_recorded_audio();
                                }
                            }
                        }
                    } else {
                        self.speech_detected = is_speech;
                    }
                }

                ui.horizontal(|ui| {
                    ui.label(format!("Mic Level: {:.0}%", self.mic_level * 100.0));
                    ui.add(egui::ProgressBar::new(self.mic_level).show_percentage());
                });

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label(format!("Volume: {:.0}%", self.speaker_volume * 100.0));
                    if ui.add(egui::Slider::new(&mut self.speaker_volume, 0.0..=1.0)).changed() {
                        // Update volume in audio playback
                        if let Some(playback) = &self.audio_playback {
                            if let Ok(mut playback) = playback.lock() {
                                playback.set_volume(self.speaker_volume);
                                tracing::info!("Volume changed to: {:.0}%", self.speaker_volume * 100.0);
                            }
                        }
                    }

                    ui.separator();

                    if ui.button("⚙ Settings").clicked() {
                        self.show_settings = !self.show_settings;
                    }
                });

                // Error display
                if let Some(error) = &self.error_message {
                    ui.colored_label(egui::Color32::RED, format!("Error: {}", error));
                }
            });
        });

        // Settings panel (modal)
        if self.show_settings {
            egui::Window::new("Settings")
                .collapsible(false)
                .show(ctx, |ui| {
                    self.settings_panel.show(ui, &mut self.config);

                    if ui.button("Close").clicked() {
                        self.show_settings = false;
                        if let Err(e) = self.config.save() {
                            self.error_message = Some(format!("Failed to save config: {}", e));
                        }
                    }
                });
        }

        // Request continuous repainting for real-time audio visualization
        ctx.request_repaint();
    }
}
