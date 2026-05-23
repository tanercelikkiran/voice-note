use voice_note_core::types::{AudioChunk, WakeWordResult};

/// Wake word detector — checks if audio starts with the word "note".
///
/// MVP approach: collects ~2 seconds of audio from speech onset,
/// sends to cloud STT for fast transcription, checks for "note" prefix.
/// Future: swap implementation for on-device keyword spotting model.
pub struct WakeWordDetector {
    /// Accumulated audio samples since speech onset.
    buffer: Vec<i16>,
    sample_rate: u32,
    /// How many samples to collect before checking (2 seconds at sample_rate).
    min_samples: usize,
    /// Whether we've already checked the current utterance.
    checked: bool,
}

impl WakeWordDetector {
    pub fn new(sample_rate: u32) -> Self {
        let min_samples = (sample_rate * 2) as usize;
        Self {
            buffer: Vec::with_capacity(min_samples),
            sample_rate,
            min_samples,
            checked: false,
        }
    }

    /// Feed audio chunk. Call this for each chunk during the "Listening" state.
    pub fn feed(&mut self, chunk: &AudioChunk) {
        if !self.checked {
            self.buffer.extend_from_slice(&chunk.samples);
        }
    }

    /// Check if we have enough audio to test the wake word.
    pub fn is_ready(&self) -> bool {
        !self.checked && self.buffer.len() >= self.min_samples
    }

    /// Get the buffered audio for STT check, and mark as checked.
    pub fn take_audio(&mut self) -> (Vec<i16>, u32) {
        self.checked = true;
        let samples = std::mem::take(&mut self.buffer);
        (samples, self.sample_rate)
    }

    /// Check transcribed text for wake word. Returns WakeWordResult.
    pub fn check_transcript(&self, transcript: &str) -> WakeWordResult {
        let lower = transcript.trim().to_lowercase();
        if lower.starts_with("note") {
            WakeWordResult::Detected
        } else if lower.contains("note") && lower.len() < 30 {
            // Short utterance containing "note" — maybe "uh note ..."
            WakeWordResult::Detected
        } else {
            WakeWordResult::NotDetected
        }
    }

    /// Reset for next utterance.
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.checked = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detects_note_prefix() {
        let detector = WakeWordDetector::new(16000);
        assert_eq!(
            detector.check_transcript("Note I need to buy groceries"),
            WakeWordResult::Detected
        );
    }

    #[test]
    fn test_detects_note_lowercase() {
        let detector = WakeWordDetector::new(16000);
        assert_eq!(
            detector.check_transcript("note buy groceries"),
            WakeWordResult::Detected
        );
    }

    #[test]
    fn test_rejects_no_note() {
        let detector = WakeWordDetector::new(16000);
        assert_eq!(
            detector.check_transcript("I need to buy groceries"),
            WakeWordResult::NotDetected
        );
    }

    #[test]
    fn test_rejects_note_mid_sentence() {
        let detector = WakeWordDetector::new(16000);
        assert_eq!(
            detector.check_transcript("I have a note about the meeting tomorrow at three"),
            WakeWordResult::NotDetected
        );
    }

    #[test]
    fn test_buffers_until_ready() {
        let mut detector = WakeWordDetector::new(16000);
        assert!(!detector.is_ready());

        let chunk = AudioChunk {
            samples: vec![0i16; 32000],
            sample_rate: 16000,
            timestamp: chrono::Utc::now(),
        };
        detector.feed(&chunk);
        assert!(detector.is_ready());
    }
}
