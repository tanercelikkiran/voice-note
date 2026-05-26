use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;
use voice_note_core::types::Note;

/// In-memory index of notes keyed by lowercase title and UUID.
pub struct NoteIndex {
    pub notes: HashMap<String, Note>,
    by_id: HashMap<Uuid, String>,
}

impl NoteIndex {
    pub fn new() -> Self {
        Self {
            notes: HashMap::new(),
            by_id: HashMap::new(),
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
                        self.insert(note);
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

        if let Some(note) = self.notes.get(&q) {
            return Some(note);
        }

        {
            let mut candidates: Vec<&Note> = self
                .notes
                .values()
                .filter(|n| n.title.to_lowercase().starts_with(&q))
                .collect();
            candidates.sort_by_key(|n| n.updated_at);
            if let Some(note) = candidates.pop() {
                return Some(note);
            }
        }

        {
            let mut candidates: Vec<&Note> = self
                .notes
                .values()
                .filter(|n| n.title.to_lowercase().contains(&q))
                .collect();
            candidates.sort_by_key(|n| n.updated_at);
            if let Some(note) = candidates.pop() {
                return Some(note);
            }
        }

        None
    }

    /// Look up a note by UUID.
    pub fn get_by_id(&self, id: Uuid) -> Option<&Note> {
        let key = self.by_id.get(&id)?;
        self.notes.get(key)
    }

    /// Full-text search across title and content (case-insensitive).
    pub fn search(&self, query: &str) -> Vec<Note> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.all_sorted();
        }
        let mut results: Vec<Note> = self
            .notes
            .values()
            .filter(|n| {
                n.title.to_lowercase().contains(&q)
                    || n.content.to_lowercase().contains(&q)
            })
            .cloned()
            .collect();
        results.sort_by_key(|n| n.updated_at);
        results.reverse();
        results
    }

    /// All notes sorted by updated_at descending.
    pub fn all_sorted(&self) -> Vec<Note> {
        let mut notes: Vec<Note> = self.notes.values().cloned().collect();
        notes.sort_by_key(|n| n.updated_at);
        notes.reverse();
        notes
    }

    pub fn insert(&mut self, note: Note) {
        self.by_id.insert(note.id, note.title.to_lowercase());
        self.notes.insert(note.title.to_lowercase(), note);
    }

    pub fn remove(&mut self, id: Uuid) {
        if let Some(key) = self.by_id.remove(&id) {
            self.notes.remove(&key);
        }
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }
}
