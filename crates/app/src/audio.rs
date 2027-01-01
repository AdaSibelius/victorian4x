//! Unobtrusive, mutable audio cues for interrupts, alerts, and refusals (D7).
//!
//! Cue detection is pure and deterministic. On macOS, cues synthesize tiny soft-envelope WAV
//! buffers played asynchronously via `afplay` on a background thread so the UI frame never stalls.

use crate::facts::Facts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCue {
    /// The log has something new that concerns the player.
    Interrupt,
    /// A new kind of problem, after the first week.
    Alert,
    /// A player command was refused by the simulation.
    Refusal,
}

/// Edge-triggered cue detector comparing consecutive snapshots.
#[derive(Default)]
pub struct CueTracker {
    initialized: bool,
    last_log_len: usize,
    last_refusal: Option<String>,
    last_started: usize,
}

impl CueTracker {
    /// Inspect `facts` and return any newly triggered cues. When `muted` is true, state still
    /// advances so unmuting later does not replay stale cues.
    /// `started` counts the problems that have started so far.
    pub fn observe(&mut self, facts: Facts<'_>, started: usize, muted: bool) -> Vec<AudioCue> {
        let snapshot = facts.snapshot;

        if !self.initialized {
            self.initialized = true;
            self.last_log_len = snapshot.log.len();
            self.last_refusal = snapshot.refusal.clone();
            self.last_started = started;
            return Vec::new();
        }

        let mut cues = Vec::new();
        let new = snapshot.log.get(self.last_log_len..).unwrap_or_default();
        if new.iter().any(|entry| facts.concerns_us(entry.interrupt)) {
            cues.push(AudioCue::Interrupt);
        }
        if snapshot.refusal.is_some() && snapshot.refusal != self.last_refusal {
            cues.push(AudioCue::Refusal);
        }
        if snapshot.days_elapsed >= 7 && started > self.last_started {
            cues.push(AudioCue::Alert);
        }

        self.last_log_len = snapshot.log.len();
        self.last_refusal = snapshot.refusal.clone();
        self.last_started = started;

        if muted {
            Vec::new()
        } else {
            cues
        }
    }
}

/// Synthesize a short, soft 16-bit mono PCM WAV tone for `cue`.
#[cfg(any(target_os = "macos", test))]
pub fn synthesize_wav(cue: AudioCue) -> Vec<u8> {
    const SAMPLE_RATE: u32 = 22_050;
    let (freq_a, freq_b, duration_ms) = match cue {
        AudioCue::Interrupt => (587.33_f32, 880.0_f32, 160_u32), // D5 -> A5 gentle chime
        AudioCue::Alert => (440.0_f32, 554.37_f32, 130_u32),     // A4 -> C#5 warm ping
        AudioCue::Refusal => (220.0_f32, 196.0_f32, 110_u32),    // A3 -> G3 soft low tone
    };
    let samples = (SAMPLE_RATE * duration_ms / 1000) as usize;
    let data_bytes = (samples * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1_u16.to_le_bytes()); // mono
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let total = samples.max(1) as f32;
    let two_pi = std::f32::consts::TAU;
    for index in 0..samples {
        let t = index as f32 / SAMPLE_RATE as f32;
        let progress = index as f32 / total;
        let freq = if progress < 0.45 { freq_a } else { freq_b };
        let attack = (progress * 18.0).min(1.0);
        let decay = (-progress * 4.2).exp();
        let amplitude = 0.22 * attack * decay;
        let wave = (two_pi * freq * t).sin() + 0.25 * (two_pi * freq * 2.0 * t).sin();
        let sample = (wave * amplitude * i16::MAX as f32).clamp(-32767.0, 32767.0) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

/// Non-blocking audio engine owned by [`crate::app::IronLedgerApp`].
pub struct AudioEngine {
    tracker: CueTracker,
    #[cfg(target_os = "macos")]
    sender: Option<crossbeam_channel::Sender<AudioCue>>,
    #[cfg(target_os = "macos")]
    worker: Option<std::thread::JoinHandle<()>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        #[cfg(target_os = "macos")]
        {
            let (sender, receiver) = crossbeam_channel::bounded::<AudioCue>(4);
            let worker = std::thread::Builder::new()
                .name("audio-cues".to_owned())
                .spawn(move || macos_worker(receiver))
                .ok();
            Self {
                tracker: CueTracker::default(),
                sender: worker.as_ref().map(|_| sender),
                worker,
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            Self {
                tracker: CueTracker::default(),
            }
        }
    }

    pub fn update(&mut self, facts: Facts<'_>, started: usize, muted: bool) {
        let cues = self.tracker.observe(facts, started, muted);
        for cue in cues {
            self.play(cue);
        }
    }

    /// Another campaign runs now, and its past is no news.
    pub fn start_over(&mut self) {
        self.tracker = CueTracker::default();
    }

    fn play(&self, _cue: AudioCue) {
        #[cfg(target_os = "macos")]
        if let Some(sender) = &self.sender {
            let _ = sender.try_send(_cue);
        }
    }
}

#[cfg(target_os = "macos")]
impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.sender = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(target_os = "macos")]
fn macos_worker(receiver: crossbeam_channel::Receiver<AudioCue>) {
    let dir = std::env::temp_dir().join("iron_ledger_audio");
    let _ = std::fs::create_dir_all(&dir);
    let paths = [
        (AudioCue::Interrupt, dir.join("interrupt.wav")),
        (AudioCue::Alert, dir.join("alert.wav")),
        (AudioCue::Refusal, dir.join("refusal.wav")),
    ];
    for (cue, path) in &paths {
        if !path.exists() {
            let _ = std::fs::write(path, synthesize_wav(*cue));
        }
    }
    while let Ok(cue) = receiver.recv() {
        let Some((_, path)) = paths.iter().find(|(kind, _)| *kind == cue) else {
            continue;
        };
        let _ = std::process::Command::new("afplay")
            .args(["-v", "0.22"])
            .arg(path)
            .status();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use runner::Projector;
    use sim::World;

    use super::*;
    use crate::saves::tests::SMALL;

    #[test]
    fn what_happened_before_a_campaign_was_loaded_makes_no_sound() {
        let world = World::new(Arc::clone(&SMALL), 42);
        let quiet = Projector::default().snapshot(&world, defs::TickSpeed::Pause, None);
        let mut loud = quiet.clone();
        loud.refusal = Some("Not enough credit".to_owned());
        let facts = |snapshot| Facts {
            defs: &SMALL,
            snapshot,
        };
        let mut engine = AudioEngine::new();
        engine.update(facts(&quiet), 0, false);
        engine.start_over();
        let cues = engine.tracker.observe(facts(&loud), 1, false);
        assert_eq!(cues, []);
        engine.start_over();
        engine.update(facts(&quiet), 0, false);
        let cues = engine.tracker.observe(facts(&loud), 1, false);
        assert_eq!(cues, [AudioCue::Refusal]);
    }
}
