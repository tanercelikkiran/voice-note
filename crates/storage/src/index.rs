use std::collections::HashMap;
use std::path::PathBuf;
use voice_note_core::types::Note;

/// In-memory index of notes keyed by lowercase title.
pub struct NoteIndex {
    pub notes: HashMap<String, Note>,
}

impl NoteIndex {
    pub fn new() -> Self {
        Self {
            notes: HashMap::new(),
        }
    }

    /// Load all notes from a directory. Each markdown file = one note.
    pub async fn load(&mut self, dir: &PathBuf) -> anyhow::Result<()> {
        let mut entries = tokio::fs::read_dir(dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "md") {
                match self.parse_note_file(&path).await {
                    Ok(note) => {
                        self.notes.insert(note.title.to_lowercase(), note);
                    }
                    Err(e) => {
                        tracing::warn!("Skipping {}: {}", path.display(), e);
                    }
                }
            }
        }
        tracing::info!("Loaded {} notes from {}", self.notes.len(), dir.display());
        Ok(())
    }

    async fn parse_note_file(&self, path: &PathBuf) -> anyhow::Result<Note> {
        let content = tokio::fs::read_to_string(path).await?;
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("untitled")
            .to_string();

        let metadata = tokio::fs::metadata(path).await?;
        let created_at = metadata
            .created()
            .or_else(|_| metadata.modified())
            .map(chrono::DateTime::from)
            .unwrap_or_else(|_| chrono::Utc::now());

        let modified_at = metadata
            .modified()
            .map(chrono::DateTime::from)
            .unwrap_or(created_at);

        Ok(Note {
            id: uuid::Uuid::new_v4(),
            title,
            content,
            created_at,
            updated_at: modified_at,
        })
    }

    /// Find a note by title prefix (case-insensitive).
    /// Returns the best match: exact > prefix > contains.
    pub fn find(&self, query: &str) -> Option<&Note> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }

        // Exact match.
        if let Some(note) = self.notes.get(&q) {
            return Some(note);
        }

        // Prefix match.
        for (key, note) in &self.notes {
            if key.starts_with(&q) {
                return Some(note);
            }
        }

        // Contains match (least preferred).
        for (key, note) in &self.notes {
            if key.contains(&q) {
                return Some(note);
            }
        }

        None
    }

    pub fn insert(&mut self, note: Note) {
        self.notes.insert(note.title.to_lowercase(), note);
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }
}
