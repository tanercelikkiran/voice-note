use std::path::PathBuf;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;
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

    /// Save a new note as a markdown file.
    pub async fn save_new(&mut self, title: &str, content: &str) -> anyhow::Result<Note> {
        let now = chrono::Utc::now();
        let note = Note {
            id: Uuid::new_v4(),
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

    /// Append content to an existing note.
    pub async fn append_to(&mut self, title: &str, content: &str) -> anyhow::Result<Note> {
        let existing = self
            .index
            .find(title)
            .ok_or_else(|| anyhow::anyhow!("No note found matching '{}'", title))?
            .clone();

        let path = self.note_path(&existing);
        if !path.exists() {
            anyhow::bail!("Note file not found: {}", path.display());
        }

        let mut file = fs::OpenOptions::new().append(true).open(&path).await?;
        file.write_all(format!("\n{}\n", content).as_bytes()).await?;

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
        tracing::info!("Appended to note: {} -> {}", existing.title, path.display());
        Ok(updated)
    }

    /// Update an existing note entirely (new title + content). Rewrites the file.
    pub async fn update(&mut self, id: Uuid, title: &str, content: &str) -> anyhow::Result<Note> {
        let existing = self
            .index
            .get_by_id(id)
            .ok_or_else(|| anyhow::anyhow!("No note found with id {}", id))?
            .clone();

        // Delete old file.
        let old_path = self.note_path(&existing);
        if old_path.exists() {
            fs::remove_file(&old_path).await?;
        }

        // Remove old index entries.
        self.index.remove(id);

        // Write new file.
        let now = chrono::Utc::now();
        let updated = Note {
            id: existing.id,
            title: title.to_string(),
            content: content.to_string(),
            created_at: existing.created_at,
            updated_at: now,
        };

        let filename = sanitize_filename(title);
        let id_prefix = &updated.id.to_string()[..8];
        let new_path = self.notes_dir.join(format!("{}-{}.md", filename, id_prefix));

        let file_content = format!("# {}\n\n{}\n", title, content);
        let mut file = fs::File::create(&new_path).await?;
        file.write_all(file_content.as_bytes()).await?;

        self.index.insert(updated.clone());
        tracing::info!("Updated note: {} -> {}", title, new_path.display());
        Ok(updated)
    }

    /// Delete a note by ID (removes file and index entry).
    pub async fn delete(&mut self, id: Uuid) -> anyhow::Result<()> {
        let existing = self
            .index
            .get_by_id(id)
            .ok_or_else(|| anyhow::anyhow!("No note found with id {}", id))?
            .clone();

        let path = self.note_path(&existing);
        if path.exists() {
            fs::remove_file(&path).await?;
        }

        self.index.remove(id);
        tracing::info!("Deleted note: {} -> {}", existing.title, path.display());
        Ok(())
    }

    /// List all notes, most recently updated first.
    pub async fn list(&self) -> anyhow::Result<Vec<Note>> {
        Ok(self.index.all_sorted())
    }

    /// Get a single note by UUID.
    pub fn get_by_id(&self, id: Uuid) -> Option<&Note> {
        self.index.get_by_id(id)
    }

    /// Find a note by title (fuzzy match).
    pub fn find_by_title(&self, title: &str) -> Option<&Note> {
        self.index.find(title)
    }

    /// Full-text search across title and content.
    pub fn search(&self, query: &str) -> Vec<Note> {
        self.index.search(query)
    }

    /// Reload the index from disk (call before writes to pick up external changes).
    pub async fn reload_index(&mut self) -> anyhow::Result<()> {
        let mut new_index = NoteIndex::new();
        new_index.load(&self.notes_dir).await?;
        self.index = new_index;
        Ok(())
    }

    // -- Synchronous wrappers for GUI callers (egui is single-threaded) --

    /// Sync wrapper: create manager, blocking on the async init.
    pub fn new_sync(notes_dir: PathBuf) -> anyhow::Result<Self> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(Self::new(notes_dir))
    }

    /// Sync wrapper: reload index from disk.
    pub fn reload_sync(&mut self) -> anyhow::Result<()> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.reload_index())
    }

    /// Sync wrapper: save a new note.
    pub fn save_new_sync(&mut self, title: &str, content: &str) -> anyhow::Result<Note> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.save_new(title, content))
    }

    /// Sync wrapper: update an existing note.
    pub fn update_sync(&mut self, id: Uuid, title: &str, content: &str) -> anyhow::Result<Note> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.update(id, title, content))
    }

    /// Sync wrapper: delete a note.
    pub fn delete_sync(&mut self, id: Uuid) -> anyhow::Result<()> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.delete(id))
    }

    fn note_path(&self, note: &Note) -> PathBuf {
        let filename = sanitize_filename(&note.title);
        let id_prefix = &note.id.to_string()[..8];
        self.notes_dir.join(format!("{}-{}.md", filename, id_prefix))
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
