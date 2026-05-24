use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration, loaded from disk via confy.
#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    /// Path to whisper GGML model (e.g., ggml-tiny.en.bin, ~75MB).
    pub whisper_model_path: PathBuf,
    /// Path to FunctionGemma GGUF model (~170MB Q4_K_M). Optional — if absent, use rules only.
    pub gemma_model_path: Option<PathBuf>,
    /// Whether to use local NLU model. If false, rule-based parser only.
    pub use_local_nlu: bool,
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

        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("voice-note");

        Self {
            whisper_model_path: data_dir.join("ggml-tiny.en.bin"),
            gemma_model_path: Some(data_dir.join("functiongemma-270m-Q4_K_M.gguf")),
            use_local_nlu: true,
            notes_dir,
            vad_threshold: 0.02,
            silence_frames: 15,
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
