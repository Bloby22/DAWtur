use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransportState {
    Stopped,
    Playing,
    Paused,
}

pub struct Transport {
    pub state: TransportState,

    // Tempo
    pub bpm: f64,
    pub beats_per_bar: u32,

    // Timeline
    pub position_beats: f64,
    pub loop_start: f64,
    pub loop_end: f64,
    pub loop_enabled: bool,

    // Metronome
    pub metronome_enabled: bool,

    // Internal timing
    last_update: Option<Instant>,
}

impl Transport {
    pub fn new() -> Self {
        Self {
            state: TransportState::Stopped,
            bpm: 120.0,
            beats_per_bar: 4,

            position_beats: 0.0,

            loop_start: 0.0,
            loop_end: 16.0,
            loop_enabled: false,

            metronome_enabled: false,

            last_update: None,
        }
    }

    pub fn play(&mut self) {
        if self.state != TransportState::Playing {
            self.state = TransportState::Playing;
            self.last_update = Some(Instant::now());
        }
    }

    pub fn pause(&mut self) {
        if self.state == TransportState::Playing {
            self.update();
            self.state = TransportState::Paused;
            self.last_update = None;
        }
    }

    pub fn stop(&mut self) {
        self.state = TransportState::Stopped;
        self.position_beats = 0.0;
        self.last_update = None;
    }

    pub fn set_bpm(&mut self, bpm: f64) {
        self.bpm = bpm.clamp(20.0, 300.0);
    }

    pub fn set_time_signature(&mut self, beats: u32) {
        self.beats_per_bar = beats.clamp(1, 16);
    }

    pub fn set_position(&mut self, beats: f64) {
        self.position_beats = beats.max(0.0);
        self.last_update = if self.state == TransportState::Playing {
            Some(Instant::now())
        } else {
            None
        };
    }

    pub fn set_loop(&mut self, start: f64, end: f64) {
        if start >= 0.0 && end > start {
            self.loop_start = start;
            self.loop_end = end;
        }
    }

    pub fn enable_loop(&mut self, enabled: bool) {
        self.loop_enabled = enabled;
    }

    pub fn enable_metronome(&mut self, enabled: bool) {
        self.metronome_enabled = enabled;
    }

    pub fn update(&mut self) {
        if self.state != TransportState::Playing {
            return;
        }

        let now = Instant::now();

        if let Some(last) = self.last_update {
            let elapsed = now.duration_since(last).as_secs_f64();

            let beats_per_second = self.bpm / 60.0;

            self.position_beats += elapsed * beats_per_second;
        }

        self.last_update = Some(now);

        if self.loop_enabled && self.position_beats >= self.loop_end {
            let loop_length = self.loop_end - self.loop_start;

            if loop_length > 0.0 {
                self.position_beats =
                    self.loop_start + (self.position_beats - self.loop_start) % loop_length;
            }
        }
    }

    pub fn current_bar(&self) -> u64 {
        (self.position_beats / self.beats_per_bar as f64).floor() as u64 + 1
    }

    pub fn current_beat(&self) -> u32 {
        (self.position_beats % self.beats_per_bar as f64).floor() as u32 + 1
    }

    pub fn current_beat_fraction(&self) -> f64 {
        self.position_beats.fract()
    }

    pub fn position_seconds(&self) -> f64 {
        self.position_beats * 60.0 / self.bpm
    }
}

impl Default for Transport {
    fn default() -> Self {
        Self::new()
    }
}
