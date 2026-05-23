/// Voice Activity Detector using RMS energy threshold.
pub struct Vad {
    threshold: f64,
    hangover_frames: usize,
    silent_count: usize,
    active: bool,
}

impl Vad {
    pub fn new(threshold: f64, hangover_frames: usize) -> Self {
        Self {
            threshold,
            hangover_frames,
            silent_count: 0,
            active: false,
        }
    }

    /// Process a frame of audio. Returns true if speech is detected.
    pub fn process(&mut self, samples: &[i16]) -> bool {
        let rms = rms(samples);

        if rms > self.threshold {
            self.silent_count = 0;
            self.active = true;
            true
        } else if self.active {
            self.silent_count += 1;
            if self.silent_count >= self.hangover_frames {
                self.active = false;
                self.silent_count = 0;
            }
            self.active
        } else {
            false
        }
    }

    /// Whether VAD currently thinks speech is happening.
    pub fn is_speaking(&self) -> bool {
        self.active
    }

    /// Reset state.
    pub fn reset(&mut self) {
        self.active = false;
        self.silent_count = 0;
    }
}

/// Compute RMS (root mean square) of samples normalized to [-1.0, 1.0].
fn rms(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples
        .iter()
        .map(|&s| {
            let norm = s as f64 / i16::MAX as f64;
            norm * norm
        })
        .sum();
    (sum_sq / samples.len() as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rms_silence() {
        let samples = vec![0i16; 160];
        let energy = rms(&samples);
        assert_eq!(energy, 0.0);
    }

    #[test]
    fn test_rms_loud() {
        let samples = vec![i16::MAX; 160];
        let energy = rms(&samples);
        assert!(energy > 0.9);
    }

    #[test]
    fn test_vad_detects_speech() {
        let mut vad = Vad::new(0.01, 10);
        let loud = vec![16000i16; 160];
        assert!(vad.process(&loud));
        assert!(vad.is_speaking());
    }

    #[test]
    fn test_vad_hangover() {
        let mut vad = Vad::new(0.01, 3);
        let loud = vec![16000i16; 160];
        let silence = vec![0i16; 160];

        vad.process(&loud);
        assert!(vad.is_speaking());

        vad.process(&silence);
        assert!(vad.is_speaking());

        vad.process(&silence);
        vad.process(&silence);
        assert!(!vad.process(&silence));
        assert!(!vad.is_speaking());
    }

    #[test]
    fn test_vad_ignores_brief_noise() {
        let mut vad = Vad::new(0.01, 5);
        let silence = vec![0i16; 160];
        let spike = vec![8000i16; 160];
        vad.process(&spike);
        assert!(vad.is_speaking());
        for _ in 0..10 {
            vad.process(&silence);
        }
        assert!(!vad.is_speaking());
    }
}
