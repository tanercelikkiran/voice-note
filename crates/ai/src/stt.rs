use anyhow::Context;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

/// Local speech-to-text using whisper.cpp.
/// Requires a GGML model file (e.g., ggml-tiny.en.bin, ~75MB).
pub struct SttClient {
    ctx: WhisperContext,
}

impl SttClient {
    /// Create a new STT client from a whisper model file path.
    pub fn new(model_path: &str) -> anyhow::Result<Self> {
        let ctx = WhisperContext::new_with_params(
            model_path,
            WhisperContextParameters::default(),
        )
        .context("Failed to load whisper model")?;
        tracing::info!("Whisper model loaded from {}", model_path);
        Ok(Self { ctx })
    }

    /// Transcribe PCM i16 audio to text.
    /// `samples` is mono i16 PCM at 16 kHz (Whisper's expected sample rate).
    pub fn transcribe(&self, samples: &[i16]) -> anyhow::Result<String> {
        let audio_f32: Vec<f32> = samples
            .iter()
            .map(|&s| s as f32 / i16::MAX as f32)
            .collect();

        let mut state = self.ctx.create_state()?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("en"));
        params.set_print_progress(false);
        params.set_print_special(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state
            .full(params, &audio_f32)
            .context("Whisper transcription failed")?;

        let num_segments = state.full_n_segments();
        let mut transcript = String::new();
        for i in 0..num_segments {
            let text = state
                .get_segment(i)
                .and_then(|s| s.to_str_lossy().ok())
                .map(|c| c.into_owned())
                .unwrap_or_default();
            if !transcript.is_empty() {
                transcript.push(' ');
            }
            transcript.push_str(text.trim());
        }

        tracing::info!("Whisper transcript: {}", transcript);
        Ok(transcript)
    }
}
