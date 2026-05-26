use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0]),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "Voice Note",
        native_options,
        Box::new(|_cc| Ok(Box::new(VoiceNoteGui::default()))),
    ) {
        eprintln!("Error: {e}");
    }
}

#[derive(Default)]
struct VoiceNoteGui {
    notes_dir: std::path::PathBuf,
    manager: Option<voice_note_storage::manager::NoteManager>,
}

impl eframe::App for VoiceNoteGui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Voice Note — coming soon");
        });
    }
}
