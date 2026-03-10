use egui::{Color32, Painter, Pos2, Rect, Stroke};

pub struct WaveformView {
    samples: Vec<f32>,
    max_samples: usize,
}

impl WaveformView {
    pub fn new(max_samples: usize) -> Self {
        Self {
            samples: Vec::new(),
            max_samples,
        }
    }

    pub fn add_samples(&mut self, new_samples: &[f32]) {
        self.samples.extend_from_slice(new_samples);
        while self.samples.len() > self.max_samples {
            self.samples.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    pub fn show(&self, ui: &mut egui::Ui, height: f32) {
        let (response, painter) = ui.allocate_painter(
            egui::Vec2::new(ui.available_width(), height),
            egui::Sense::hover(),
        );

        let rect = response.rect;
        self.draw_waveform(&painter, rect);
    }

    fn draw_waveform(&self, painter: &Painter, rect: Rect) {
        // Draw background
        painter.rect_filled(rect, 0.0, Color32::from_gray(30));

        if self.samples.is_empty() {
            return;
        }

        let mid_y = rect.center().y;
        let width = rect.width();
        let height = rect.height();

        let samples_per_pixel = (self.samples.len() as f32 / width).max(1.0);

        let mut points = Vec::new();

        for x in 0..width as usize {
            let sample_index = (x as f32 * samples_per_pixel) as usize;
            if sample_index < self.samples.len() {
                let sample = self.samples[sample_index];
                let y = mid_y - (sample * height * 0.4);
                points.push(Pos2::new(rect.min.x + x as f32, y));
            }
        }

        // Draw waveform
        if points.len() > 1 {
            painter.add(egui::Shape::line(
                points,
                Stroke::new(2.0, Color32::from_rgb(100, 200, 255)),
            ));
        }

        // Draw center line
        painter.line_segment(
            [
                Pos2::new(rect.min.x, mid_y),
                Pos2::new(rect.max.x, mid_y),
            ],
            Stroke::new(1.0, Color32::from_gray(80)),
        );
    }
}

impl Default for WaveformView {
    fn default() -> Self {
        Self::new(1000)
    }
}
