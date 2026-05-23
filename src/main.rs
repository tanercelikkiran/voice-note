use tracing::info;
use tracing_subscriber::EnvFilter;
use voice_note_app::config::AppConfig;
use voice_note_app::orchestrator::Orchestrator;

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

    // Load configuration.
    let config = AppConfig::load().map_err(|e| {
        eprintln!(
            "Failed to load config. Set DEEPGRAM_API_KEY and ANTHROPIC_API_KEY in config.\n\
             Config file location: {}\n\
             Error: {}",
            confy::get_configuration_file_path("voice-note", "config")
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "unknown".into()),
            e
        );
        e
    })?;

    // Validate API keys.
    if config.deepgram_api_key.is_empty() {
        anyhow::bail!("DEEPGRAM_API_KEY is not set in config");
    }
    if config.anthropic_api_key.is_empty() {
        anyhow::bail!("ANTHROPIC_API_KEY is not set in config");
    }

    // Create and run orchestrator.
    let mut orchestrator = Orchestrator::new(config).await?;

    info!("Voice Note is listening. Say 'note' to create a note. Press Ctrl+C to exit.");

    // Run orchestrator alongside Ctrl+C signal handling.
    // orchestrator.run() is not Send (CpalCapturer holds raw pointers),
    // so we use tokio::select! instead of tokio::spawn.
    tokio::select! {
        result = orchestrator.run() => {
            if let Err(e) = result {
                tracing::error!("Orchestrator error: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
            orchestrator.stop();
        }
    }

    info!("Shutting down...");
    info!("Voice Note stopped.");

    Ok(())
}
