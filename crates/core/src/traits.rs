use async_trait::async_trait;
use uuid::Uuid;
use crate::types::{AudioChunk, Note, NoteAction};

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

/// Note storage -- full CRUD + search.
#[async_trait]
pub trait NoteStorage: Send + Sync {
    async fn save_new(&self, title: &str, content: &str) -> anyhow::Result<Note>;
    async fn append_to(&self, title: &str, content: &str) -> anyhow::Result<Note>;
    async fn update(&self, id: Uuid, title: &str, content: &str) -> anyhow::Result<Note>;
    async fn delete(&self, id: Uuid) -> anyhow::Result<()>;
    async fn list(&self) -> anyhow::Result<Vec<Note>>;
    async fn get_by_id(&self, id: Uuid) -> anyhow::Result<Option<Note>>;
    async fn find_by_title(&self, title: &str) -> anyhow::Result<Option<Note>>;
    async fn search(&self, query: &str) -> anyhow::Result<Vec<Note>>;
}
