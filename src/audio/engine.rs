use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Stream, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EngineState {
    Stopped,
    Running,
}

pub struct AudioEngine {
    device: Device,
    config: StreamConfig,
    stream: Option<Stream>,
    state: Arc<AtomicBool>,
    volume: Arc<Mutex<f32>>,
}

impl AudioEngine {
    pub fn new() -> Result<Self, String> {
        let host = cpal::default_host();

        let device = host
            .default_output_device()
            .ok_or("Failed to get default output device")?;

        let supported_config = device
            .default_output_config()
            .map_err(|e| format!("Failed to get default output config: {}", e))?;

        let config: StreamConfig = supported_config.into();

        Ok(Self {
            device,
            config,
            stream: None,
            state: Arc::new(AtomicBool::new(false)),
            volume: Arc::new(Mutex::new(0.5)),
        })
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.stream.is_some() {
            return Ok(());
        }

        let state = Arc::clone(&self.state);
        let volume = Arc::clone(&self.volume);

        let stream = self
            .device
            .build_output_stream(
                &self.config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let vol = *volume.lock().unwrap();

                    for sample in data.iter_mut() {
                        *sample = 0.0 * vol;
                    }
                },
                move |err| {
                    eprintln!("DAWtur Audio Error: {err}");
                    state.store(false, Ordering::Relaxed);
                },
                None,
            )
            .map_err(|e| e.to_string())?;

        stream.play().map_err(|e| e.to_string())?;

        self.stream = Some(stream);
        self.state.store(true, Ordering::Relaxed);

        Ok(())
    }

    pub fn stop(&mut self) {
        self.stream = None;
        self.state.store(false, Ordering::Relaxed);
    }

    pub fn set_volume(&self, value: f32) {
        let mut volume = self.volume.lock().unwrap();
        *volume = value.clamp(0.0, 1.0);
    }

    pub fn get_state(&self) -> EngineState {
        if self.state.load(Ordering::Relaxed) {
            EngineState::Running
        } else {
            EngineState::Stopped
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.config.sample_rate.0
    }

    pub fn channels(&self) -> u16 {
        self.config.channels
    }
}
