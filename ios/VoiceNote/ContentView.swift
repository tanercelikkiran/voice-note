import SwiftUI

struct ContentView: View {
    @EnvironmentObject var viewModel: NoteViewModel
    @State private var showingNewNote = false

    var body: some View {
        NavigationStack {
            List(viewModel.notes) { note in
                NavigationLink(value: note.id) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(note.title)
                            .font(.headline)
                        Text(note.updated_at)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .navigationTitle("Voice Note")
            .navigationDestination(for: String.self) { noteId in
                NoteEditView(noteId: noteId)
            }
            .searchable(text: $viewModel.searchQuery)
            .onChange(of: viewModel.searchQuery) {
                viewModel.loadNotes()
            }
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button {
                        showingNewNote = true
                    } label: {
                        Image(systemName: "plus")
                    }
                }
            }
            .sheet(isPresented: $showingNewNote) {
                NoteEditView(noteId: nil)
            }
            .overlay {
                if viewModel.notes.isEmpty {
                    ContentUnavailableView(
                        "No Notes",
                        systemImage: "note.text",
                        description: Text("Create a note or use voice input.")
                    )
                }
            }
        }
    }
}
