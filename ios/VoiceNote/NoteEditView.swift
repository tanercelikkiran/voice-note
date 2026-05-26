import SwiftUI

struct NoteEditView: View {
    let noteId: String?
    @EnvironmentObject var viewModel: NoteViewModel
    @Environment(\.dismiss) private var dismiss

    @State private var title: String = ""
    @State private var content: String = ""
    @State private var errorMessage: String?

    var body: some View {
        Form {
            Section("Title") {
                TextField("Note title", text: $title)
            }
            Section("Content") {
                TextEditor(text: $content)
                    .frame(minHeight: 200)
            }
            if let error = errorMessage {
                Section {
                    Text(error).foregroundStyle(.red)
                }
            }
            Section {
                Button("Save") {
                    guard !title.trimmingCharacters(in: .whitespaces).isEmpty else {
                        errorMessage = "Title is required."
                        return
                    }
                    if viewModel.saveNote(id: noteId, title: title, content: content) {
                        dismiss()
                    } else {
                        errorMessage = "Failed to save note."
                    }
                }
                if noteId != nil {
                    Button("Delete", role: .destructive) {
                        if viewModel.deleteNote(id: noteId!) {
                            dismiss()
                        } else {
                            errorMessage = "Failed to delete note."
                        }
                    }
                }
            }
        }
        .navigationTitle(noteId == nil ? "New Note" : "Edit Note")
        .onAppear {
            if let id = noteId, let note = viewModel.getNote(id: id) {
                title = note.title
                content = note.content
            }
        }
    }
}
