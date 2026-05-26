use std::path::PathBuf;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;
use voice_note_core::types::Note;
use voice_note_storage::manager::NoteManager;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let notes_dir = dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("voice-notes");

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Voice Note",
        native_options,
        Box::new(move |_cc| {
            let manager = NoteManager::new_sync(notes_dir.clone()).ok();
            Ok(Box::new(VoiceNoteGui {
                notes_dir,
                manager,
                notes: Vec::new(),
                selected_id: None,
                search_query: String::new(),
                edit_title: String::new(),
                edit_content: String::new(),
                status_msg: String::new(),
                error_msg: String::new(),
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {}", e))?;

    Ok(())
}

struct VoiceNoteGui {
    notes_dir: PathBuf,
    manager: Option<NoteManager>,
    notes: Vec<Note>,
    selected_id: Option<Uuid>,
    search_query: String,
    edit_title: String,
    edit_content: String,
    status_msg: String,
    error_msg: String,
}

impl VoiceNoteGui {
    fn reload_notes(&mut self) {
        if let Some(ref mut mgr) = self.manager {
            let _ = mgr.reload_sync();
            self.notes = mgr.search(&self.search_query);
        }
    }

    fn select_note(&mut self, id: Uuid) {
        if let Some(ref mgr) = self.manager {
            if let Some(note) = mgr.get_by_id(id) {
                self.selected_id = Some(id);
                self.edit_title = note.title.clone();
                self.edit_content = note.content.clone();
                self.error_msg.clear();
            }
        }
    }

    fn save_current(&mut self) {
        let Some(ref mut mgr) = self.manager else { return };
        let _ = mgr.reload_sync();

        if let Some(id) = self.selected_id {
            match mgr.update_sync(id, &self.edit_title, &self.edit_content) {
                Ok(_) => {
                    self.status_msg = format!("Note '{}' updated.", self.edit_title);
                    self.error_msg.clear();
                    self.notes = mgr.search(&self.search_query);
                }
                Err(e) => {
                    self.error_msg = format!("Failed to update: {}", e);
                }
            }
        } else if !self.edit_title.trim().is_empty() {
            match mgr.save_new_sync(&self.edit_title, &self.edit_content) {
                Ok(note) => {
                    self.selected_id = Some(note.id);
                    self.status_msg = format!("Note '{}' created.", note.title);
                    self.error_msg.clear();
                    self.notes = mgr.search(&self.search_query);
                }
                Err(e) => {
                    self.error_msg = format!("Failed to save: {}", e);
                }
            }
        }
    }

    fn delete_selected(&mut self) {
        let Some(ref mut mgr) = self.manager else { return };
        if let Some(id) = self.selected_id {
            match mgr.delete_sync(id) {
                Ok(()) => {
                    self.status_msg = format!("Note '{}' deleted.", self.edit_title);
                    self.selected_id = None;
                    self.edit_title.clear();
                    self.edit_content.clear();
                    self.error_msg.clear();
                    self.notes = mgr.search(&self.search_query);
                }
                Err(e) => {
                    self.error_msg = format!("Failed to delete: {}", e);
                }
            }
        }
    }

    fn new_note(&mut self) {
        self.selected_id = None;
        self.edit_title.clear();
        self.edit_content.clear();
        self.error_msg.clear();
        self.status_msg.clear();
    }
}

impl eframe::App for VoiceNoteGui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Reload notes periodically to pick up external changes from the voice daemon.
        self.reload_notes();

        // Left panel: note list + search
        egui::SidePanel::left("note_list")
            .resizable(true)
            .default_width(280.0)
            .min_width(200.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Notes");
                });
                ui.separator();

                // Search bar
                ui.horizontal(|ui| {
                    ui.label("Search:");
                    if ui.text_edit_singleline(&mut self.search_query).changed() {
                        self.reload_notes();
                    }
                });

                ui.separator();

                // New note button
                if ui.button("+ New Note").clicked() {
                    self.new_note();
                }

                ui.separator();

                // Note list
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.notes.is_empty() {
                        ui.label("No notes yet. Create one with voice or click '+ New Note'.");
                    }
                    // Clone to avoid borrow issues.
                    let notes: Vec<Note> = self.notes.clone();
                    for note in &notes {
                        let selected = self.selected_id == Some(note.id);
                        let label = format!(
                            "{} ({})",
                            note.title,
                            note.updated_at.format("%m/%d %H:%M")
                        );
                        if ui.selectable_label(selected, &label).clicked() {
                            self.select_note(note.id);
                        }
                    }
                });
            });

        // Central panel: editor
        egui::CentralPanel::default().show(ctx, |ui| {
            // Status/error bar
            if !self.status_msg.is_empty() {
                ui.colored_label(egui::Color32::GREEN, &self.status_msg);
            }
            if !self.error_msg.is_empty() {
                ui.colored_label(egui::Color32::RED, &self.error_msg);
            }

            ui.horizontal(|ui| {
                ui.label("Title:");
                ui.text_edit_singleline(&mut self.edit_title);
            });

            ui.separator();

            ui.label("Content (markdown):");
            egui::ScrollArea::vertical()
                .id_salt("note_content_editor")
                .min_scrolled_height(300.0)
                .show(ui, |ui| {
                    ui.text_edit_multiline(&mut self.edit_content);
                });

            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    self.save_current();
                }
                if self.selected_id.is_some() {
                    if ui.button("Delete").clicked() {
                        self.delete_selected();
                    }
                }
                if ui.button("New").clicked() {
                    self.new_note();
                }
            });

            // Note count footer
            ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
                ui.label(format!("{} notes in {}", self.notes.len(), self.notes_dir.display()));
            });
        });

        // Request repaint periodically (debounced by egui).
        ctx.request_repaint_after(std::time::Duration::from_secs(5));
    }
}
