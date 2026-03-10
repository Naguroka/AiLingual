use anyhow::{Result, Context};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Stream, StreamConfig};
use ringbuf::{HeapRb, SharedRb, storage::Heap, traits::{Consumer as ConsumerTrait, Producer as ProducerTrait, Observer, SplitRef}};
use std::sync::{Arc, Mutex};

pub struct AudioCapture {
    device: Device,
    config: StreamConfig,
    stream: Option<Stream>,
    ring_buffer: Arc<Mutex<SharedRb<Heap<f32>>>>,
    is_capturing: bool,
    current_level: Arc<Mutex<f32>>,
}

impl AudioCapture {
    pub fn new(device_name: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();

        let device = if let Some(name) = device_name {
            host.input_devices()?
                .find(|d| d.name().ok().as_deref() == Some(name))
                .context("Input device not found")?
        } else {
            host.default_input_device()
                .context("No input device available")?
        };

        tracing::info!("Using input device: {:?}", device.name());

        let config = device.default_input_config()?;
        tracing::info!("Default input config: {:?}", config);

        // Create ring buffer for audio data (5 seconds at 16kHz)
        let ring_buffer = Arc::new(Mutex::new(HeapRb::<f32>::new(16000 * 5).into()));

        Ok(Self {
            device,
            config: config.into(),
            stream: None,
            ring_buffer,
            is_capturing: false,
            current_level: Arc::new(Mutex::new(0.0)),
        })
    }

    pub fn start(&mut self) -> Result<()> {
        if self.is_capturing {
            return Ok(());
        }

        let ring_buffer = self.ring_buffer.clone();
        let current_level = self.current_level.clone();
        let err_fn = |err| tracing::error!("Audio capture error: {}", err);

        let stream = self.device.build_input_stream(
            &self.config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                // Calculate RMS level from this chunk
                let sum: f32 = data.iter().map(|&s| s * s).sum();
                let rms = (sum / data.len() as f32).sqrt();

                // Update current level
                if let Ok(mut level) = current_level.lock() {
                    *level = rms;
                }

                // Store samples in ring buffer
                if let Ok(mut rb) = ring_buffer.lock() {
                    let (mut producer, _consumer) = (*rb).split_ref();
                    for &sample in data {
                        // Drop samples if buffer is full
                        let _ = producer.try_push(sample);
                    }
                }
            },
            err_fn,
            None,
        )?;

        stream.play()?;
        self.stream = Some(stream);
        self.is_capturing = true;

        tracing::info!("Audio capture started");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        if let Some(stream) = self.stream.take() {
            stream.pause()?;
            self.is_capturing = false;
            tracing::info!("Audio capture stopped");
        }
        Ok(())
    }

    pub fn read_samples(&self, num_samples: usize) -> Vec<f32> {
        let mut samples = Vec::with_capacity(num_samples);

        if let Ok(mut rb) = self.ring_buffer.lock() {
            let (_producer, mut consumer) = (*rb).split_ref();
            for _ in 0..num_samples {
                if let Some(sample) = consumer.try_pop() {
                    samples.push(sample);
                } else {
                    break;
                }
            }
        }

        samples
    }

    pub fn available_samples(&self) -> usize {
        self.ring_buffer.lock().map(|rb| rb.occupied_len()).unwrap_or(0)
    }

    pub fn get_level(&self) -> f32 {
        self.current_level.lock().map(|level| *level).unwrap_or(0.0)
    }

    pub fn list_devices() -> Result<Vec<String>> {
        let host = cpal::default_host();
        let devices: Vec<String> = host
            .input_devices()?
            .filter_map(|d| d.name().ok())
            .collect();
        Ok(devices)
    }
}

impl Drop for AudioCapture {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
