use std::sync::atomic::Ordering;
use tracing::info;
use tracing_subscriber::EnvFilter;
use voice_note_app::config::AppConfig;
use voice_note_app::orchestrator::Orchestrator;

/// Check that an audio input device is available.
fn check_audio_device() -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};
    match cpal::default_host().default_input_device() {
        Some(dev) => {
            tracing::info!(
                "Audio input device: {}",
                dev.name().unwrap_or_else(|_| "unknown".into())
            );
            true
        }
        None => {
            eprintln!("No audio input device detected. Connect a microphone and try again.");
            false
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("Voice Note starting up...");

    // Pre-flight: check audio device exists before loading models.
    if !check_audio_device() {
        anyhow::bail!("Audio device check failed. See docs/setup for platform instructions.");
    }

    // Load configuration.
    let config = AppConfig::load().map_err(|e| {
        eprintln!("Config error: {}", e);
        e
    })?;

    // Check whisper model (required).
    if !config.whisper_model_path.exists() {
        eprintln!(
            "Whisper model not found: {}\n\
             Download: curl -L https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin \
             -o \"{}\"",
            config.whisper_model_path.display(),
            config.whisper_model_path.display(),
        );
        anyhow::bail!("Whisper model not found");
    }

    // Check FunctionGemma model (optional — rule-based fallback works without it).
    if config.use_local_nlu {
        if let Some(ref path) = config.gemma_model_path {
            if !path.exists() {
                tracing::warn!(
                    "FunctionGemma model not found at {}. Rule-based parser will be used instead.\n\
                     Download Q4_K_M GGUF:\n  \
                     curl -L https://huggingface.co/unsloth/functiongemma-270m-it-GGUF/resolve/main/functiongemma-270m-it-Q4_K_M.gguf \
                     -o \"{}\"\n\
                     Or set use_local_nlu=false in config to suppress this warning.",
                    path.display(),
                    path.display(),
                );
            }
        }
    }

    info!("Loading models...");
    info!("  Whisper: ~75MB (always loaded)");
    if config.use_local_nlu {
        info!("  FunctionGemma: ~170MB (optional, fallback to rules if absent)");
    } else {
        info!("  NLU: rule-based parser only (use_local_nlu=false)");
    }

    // Create and run orchestrator.
    let mut orchestrator = Orchestrator::new(config).await?;

    info!("Voice Note is listening. Say 'note' to create a note. Press Ctrl+C to exit.");

    // Clone running flag for external shutdown signaling.
    let running = orchestrator.running();

    // Spawn separate Ctrl+C handler.
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        info!("Shutdown signal received");
        running.store(false, Ordering::SeqCst);
    });

    orchestrator.run().await?;

    info!("Voice Note stopped.");
    Ok(())
}
