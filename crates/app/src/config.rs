use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration, loaded from disk via confy.
#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    /// Deepgram API key.
    pub deepgram_api_key: String,
    /// Anthropic API key.
    pub anthropic_api_key: String,
    /// Directory where notes are stored.
    pub notes_dir: PathBuf,
    /// RMS energy threshold for VAD (0.0 - 1.0).
    pub vad_threshold: f64,
    /// Number of silent frames before ending a recording.
    pub silence_frames: usize,
    /// Seconds of silence before ending a recording.
    pub silence_timeout_secs: f64,
    /// Audio sample rate.
    pub sample_rate: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        let notes_dir = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("voice-notes");

        Self {
            deepgram_api_key: String::new(),
            anthropic_api_key: String::new(),
            notes_dir,
            vad_threshold: 0.02,
            silence_frames: 15,       // ~300ms at 20ms frames
            silence_timeout_secs: 1.5,
            sample_rate: 16000,
        }
    }
}

impl AppConfig {
    /// Load config from the standard location, or create default.
    pub fn load() -> anyhow::Result<Self> {
        let cfg: Self = confy::load("voice-note", "config")?;
        std::fs::create_dir_all(&cfg.notes_dir)?;
        Ok(cfg)
    }
}
