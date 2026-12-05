#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
    pub channels: usize,
    pub sample_rate: u32,
}

impl AudioBuffer {
    pub fn new(channels: usize, sample_rate: u32) -> Self {
        Self {
            samples: Vec::new(),
            channels: channels.max(1),
            sample_rate,
        }
    }

    pub fn with_capacity(channels: usize, sample_rate: u32, frames: usize) -> Self {
        Self {
            samples: vec![0.0; frames * channels.max(1)],
            channels: channels.max(1),
            sample_rate,
        }
    }

    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels
    }

    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 {
            return 0.0;
        }

        self.frames() as f64 / self.sample_rate as f64
    }

    pub fn clear(&mut self) {
        self.samples.fill(0.0);
    }

    pub fn get_sample(&self, frame: usize, channel: usize) -> Option<f32> {
        if frame >= self.frames() || channel >= self.channels {
            return None;
        }

        self.samples.get(frame * self.channels + channel).copied()
    }

    pub fn set_sample(&mut self, frame: usize, channel: usize, value: f32) {
        if frame < self.frames() && channel < self.channels {
            let index = frame * self.channels + channel;
            self.samples[index] = value.clamp(-1.0, 1.0);
        }
    }

    pub fn apply_gain(&mut self, gain: f32) {
        for sample in &mut self.samples {
            *sample = (*sample * gain).clamp(-1.0, 1.0);
        }
    }

    pub fn normalize(&mut self) {
        let peak = self.samples.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);

        if peak > 0.0 {
            self.apply_gain(1.0 / peak);
        }
    }

    pub fn mix(&mut self, other: &AudioBuffer) {
        if self.channels != other.channels {
            return;
        }

        let length = self.samples.len().min(other.samples.len());

        for i in 0..length {
            self.samples[i] += other.samples[i];
        }
    }

    pub fn resize(&mut self, frames: usize) {
        self.samples.resize(frames * self.channels, 0.0);
    }

    pub fn silence(&mut self) {
        self.samples.fill(0.0);
    }
}

impl Default for AudioBuffer {
    fn default() -> Self {
        Self::new(2, 44100)
    }
}
