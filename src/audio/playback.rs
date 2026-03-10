use anyhow::{Result, Context};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Stream, StreamConfig};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::io::Cursor;
use std::sync::{Arc, Mutex};

pub struct AudioPlayback {
    device: Device,
    config: StreamConfig,
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Arc<Mutex<Sink>>,
    volume: f32,
}

// SAFETY: AudioPlayback is always wrapped in Arc<Mutex<>> when shared across threads,
// which provides the necessary synchronization. The underlying audio handles are
// thread-safe when accessed through the Mutex.
unsafe impl Send for AudioPlayback {}

impl AudioPlayback {
    pub fn new(device_name: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();

        let device = if let Some(name) = device_name {
            host.output_devices()?
                .find(|d| d.name().ok().as_deref() == Some(name))
                .context("Output device not found")?
        } else {
            host.default_output_device()
                .context("No output device available")?
        };

        tracing::info!("Using output device: {:?}", device.name());

        let config = device.default_output_config()?;
        tracing::info!("Default output config: {:?}", config);

        let (_stream, stream_handle) = OutputStream::try_from_device(&device)?;
        let sink = Sink::try_new(&stream_handle)?;

        Ok(Self {
            device,
            config: config.into(),
            _stream,
            stream_handle,
            sink: Arc::new(Mutex::new(sink)),
            volume: 0.7,
        })
    }

    pub fn play_wav(&self, wav_data: &[u8]) -> Result<()> {
        let cursor = Cursor::new(wav_data.to_vec());
        let source = Decoder::new(cursor)?;

        let sink = self.sink.lock().unwrap();
        sink.append(source);

        Ok(())
    }

    pub fn play_samples(&self, samples: &[f32], sample_rate: u32) -> Result<()> {
        // Convert f32 samples to i16 WAV format
        let wav_data = self.samples_to_wav(samples, sample_rate)?;
        self.play_wav(&wav_data)
    }

    fn samples_to_wav(&self, samples: &[f32], sample_rate: u32) -> Result<Vec<u8>> {
        use hound::{WavSpec, WavWriter};

        let spec = WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = WavWriter::new(&mut cursor, spec)?;

            for &sample in samples {
                let sample_i16 = (sample * i16::MAX as f32) as i16;
                writer.write_sample(sample_i16)?;
            }

            writer.finalize()?;
        }

        Ok(cursor.into_inner())
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        self.sink.lock().unwrap().set_volume(self.volume);
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_playing(&self) -> bool {
        !self.sink.lock().unwrap().empty()
    }

    pub fn stop(&self) {
        self.sink.lock().unwrap().stop();
    }

    pub fn pause(&self) {
        self.sink.lock().unwrap().pause();
    }

    pub fn resume(&self) {
        self.sink.lock().unwrap().play();
    }

    pub fn list_devices() -> Result<Vec<String>> {
        let host = cpal::default_host();
        let devices: Vec<String> = host
            .output_devices()?
            .filter_map(|d| d.name().ok())
            .collect();
        Ok(devices)
    }
}
