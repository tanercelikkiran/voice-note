use async_trait::async_trait;
use crate::types::{AppState, AudioChunk, Note, NoteAction};

/// Audio capture — platform-specific implementation.
#[async_trait]
pub trait AudioCapture: Send + Sync {
    async fn start(&mut self) -> anyhow::Result<()>;
    async fn stop(&mut self) -> anyhow::Result<()>;
    async fn next_chunk(&mut self) -> Option<AudioChunk>;
    fn sample_rate(&self) -> u32;
}

/// Speech-to-text client.
#[async_trait]
pub trait SttClient: Send + Sync {
    async fn transcribe(&self, samples: &[i16], sample_rate: u32) -> anyhow::Result<String>;
}

/// NLU client.
#[async_trait]
pub trait NluClient: Send + Sync {
    async fn parse(&self, transcript: &str) -> anyhow::Result<NoteAction>;
}

/// Note storage.
#[async_trait]
pub trait NoteStorage: Send + Sync {
    async fn save_new(&self, title: &str, content: &str) -> anyhow::Result<Note>;
    async fn append_to(&self, title: &str, content: &str) -> anyhow::Result<Note>;
    async fn list(&self) -> anyhow::Result<Vec<Note>>;
    async fn find_by_title(&self, title: &str) -> anyhow::Result<Option<Note>>;
}

/// Application state change callback.
#[async_trait]
pub trait AppStateListener: Send + Sync {
    async fn on_state_change(&self, old: AppState, new: AppState);
    async fn on_note_saved(&self, note: &Note);
    async fn on_error(&self, error: &str);
}
