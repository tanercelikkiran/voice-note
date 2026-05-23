use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Audio capture error: {0}")]
    AudioCapture(String),
    #[error("STT service error: {0}")]
    Stt(String),
    #[error("NLU service error: {0}")]
    Nlu(String),
    #[error("Storage error: {0}")]
    Storage(String),
    #[error("Configuration error: {0}")]
    Config(String),
}
