use std::path::PathBuf;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use voice_note_core::types::Note;

use crate::index::NoteIndex;

/// Manages note storage as markdown files on disk.
pub struct NoteManager {
    notes_dir: PathBuf,
    index: NoteIndex,
}

impl NoteManager {
    /// Create a new manager. Creates the notes directory if it doesn't exist.
    pub async fn new(notes_dir: PathBuf) -> anyhow::Result<Self> {
        fs::create_dir_all(&notes_dir).await?;
        let mut index = NoteIndex::new();
        index.load(&notes_dir).await?;
        Ok(Self { notes_dir, index })
    }

    /// Get the notes directory path.
    pub fn notes_dir(&self) -> &PathBuf {
        &self.notes_dir
    }

    /// Save a new note as a markdown file. Filename = sanitized title.
    pub async fn save_new(&mut self, title: &str, content: &str) -> anyhow::Result<Note> {
        let now = chrono::Utc::now();
        let note = Note {
            id: uuid::Uuid::new_v4(),
            title: title.to_string(),
            content: content.to_string(),
            created_at: now,
            updated_at: now,
        };

        let filename = sanitize_filename(title);
        let id_prefix = &note.id.to_string()[..8];
        let path = self.notes_dir.join(format!("{}-{}.md", filename, id_prefix));

        let file_content = format!("# {}\n\n{}\n", title, content);
        let mut file = fs::File::create(&path).await?;
        file.write_all(file_content.as_bytes()).await?;

        self.index.insert(note.clone());
        tracing::info!("Saved new note: {} -> {}", title, path.display());
        Ok(note)
    }

    /// Append content to an existing note. Finds by title match via index.
    pub async fn append_to(
        &mut self,
        title: &str,
        content: &str,
    ) -> anyhow::Result<Note> {
        let existing = self
            .index
            .find(title)
            .ok_or_else(|| anyhow::anyhow!("No note found matching '{}'", title))?
            .clone();

        let filename = sanitize_filename(&existing.title);
        let id_prefix = &existing.id.to_string()[..8];
        let path = self.notes_dir.join(format!("{}-{}.md", filename, id_prefix));

        if !path.exists() {
            anyhow::bail!("Note file not found: {}", path.display());
        }

        // Append to file.
        let mut file = fs::OpenOptions::new().append(true).open(&path).await?;
        file.write_all(format!("\n{}\n", content).as_bytes()).await?;

        // Re-read to get updated content.
        let updated_content = fs::read_to_string(&path).await?;
        let now = chrono::Utc::now();

        let updated = Note {
            id: existing.id,
            title: existing.title.clone(),
            content: updated_content,
            created_at: existing.created_at,
            updated_at: now,
        };

        self.index.insert(updated.clone());
        tracing::info!(
            "Appended to note: {} -> {}",
            existing.title,
            path.display()
        );
        Ok(updated)
    }

    /// List all notes by reading from the index.
    pub async fn list(&self) -> anyhow::Result<Vec<Note>> {
        let mut notes: Vec<Note> = self
            .index
            .notes
            .values()
            .cloned()
            .collect();
        notes.sort_by_key(|n| n.updated_at);
        notes.reverse();
        Ok(notes)
    }

    /// Reload the index from disk.
    pub async fn reload_index(&mut self) -> anyhow::Result<()> {
        let mut new_index = NoteIndex::new();
        new_index.load(&self.notes_dir).await?;
        self.index = new_index;
        Ok(())
    }
}

/// Sanitize a string for use as a filename.
fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim()
        .replace(' ', "-")
        .to_lowercase()
}
