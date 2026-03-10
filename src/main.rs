mod app;
mod audio;
mod ai;
mod ui;
mod config;

use anyhow::Result;
use tracing_subscriber::{EnvFilter, fmt};

fn main() -> Result<()> {
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info"))
        )
        .init();

    tracing::info!("Starting AiLingual...");

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([900.0, 700.0])
        .with_min_inner_size([600.0, 400.0]);

    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "AiLingual - Bilingual Conversation Practice",
        options,
        Box::new(|cc| Ok(Box::new(app::AiLingualApp::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("Failed to run app: {}", e))?;

    Ok(())
}

fn load_icon() -> Option<egui::IconData> {
    // Try to load icon from file
    if let Ok(icon_bytes) = std::fs::read("assets/icon.png") {
        if let Ok(image) = image::load_from_memory(&icon_bytes) {
            let image = image.into_rgba8();
            let (width, height) = image.dimensions();
            let rgba = image.into_raw();

            return Some(egui::IconData {
                rgba,
                width,
                height,
            });
        }
    }

    tracing::warn!("Icon file not found, using default");
    None
}
