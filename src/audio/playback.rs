use hound;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

pub struct AudioClip {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
    pub position: usize,
}

impl AudioClip {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let mut reader =
            hound::WavReader::open(path).map_err(|e| format!("WAV loading error: {e}"))?;

        let spec = reader.spec();

        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?,

            hound::SampleFormat::Int => {
                let max_value = (1_i64 << (spec.bits_per_sample - 1)) as f32;

                reader
                    .samples::<i32>()
                    .map(|s| s.map(|sample| sample as f32 / max_value))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|e| e.to_string())?
            }
        };

        Ok(Self {
            samples,
            sample_rate: spec.sample_rate,
            channels: spec.channels,
            position: 0,
        })
    }

    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 || self.channels == 0 {
            return 0.0;
        }

        self.samples.len() as f64 / (self.sample_rate as f64 * self.channels as f64)
    }

    pub fn reset(&mut self) {
        self.position = 0;
    }

    pub fn is_finished(&self) -> bool {
        self.position >= self.samples.len()
    }
}

pub struct Playback {
    pub state: PlaybackState,
    pub clip: Option<AudioClip>,
    pub volume: f32,
}

impl Playback {
    pub fn new() -> Self {
        Self {
            state: PlaybackState::Stopped,
            clip: None,
            volume: 1.0,
        }
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), String> {
        let clip = AudioClip::load(path)?;

        self.clip = Some(clip);
        self.state = PlaybackState::Stopped;

        Ok(())
    }

    pub fn play(&mut self) {
        if let Some(clip) = &mut self.clip {
            if clip.is_finished() {
                clip.reset();
            }

            self.state = PlaybackState::Playing;
        }
    }

    pub fn pause(&mut self) {
        if self.state == PlaybackState::Playing {
            self.state = PlaybackState::Paused;
        }
    }

    pub fn stop(&mut self) {
        self.state = PlaybackState::Stopped;

        if let Some(clip) = &mut self.clip {
            clip.reset();
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn duration(&self) -> f64 {
        self.clip
            .as_ref()
            .map(|clip| clip.duration())
            .unwrap_or(0.0)
    }
}

impl Default for Playback {
    fn default() -> Self {
        Self::new()
    }
}
