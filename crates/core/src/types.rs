use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single chunk of captured audio samples (16-bit mono PCM).
#[derive(Clone, Debug)]
pub struct AudioChunk {
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub timestamp: DateTime<Utc>,
}

/// Result of NLU processing — what action to take with the note.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum NoteAction {
    #[serde(rename = "new")]
    New {
        title: String,
        content: String,
    },
    #[serde(rename = "append")]
    Append {
        existing_title: String,
        content: String,
    },
}

/// A saved note stored on disk.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Application state machine states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppState {
    Idle,
    Listening,
    Recording,
    Processing,
    Saving,
    Error,
}

/// Wake word detection result.
#[derive(Clone, Debug, PartialEq)]
pub enum WakeWordResult {
    Detected,
    NotDetected,
    Uncertain,
}
