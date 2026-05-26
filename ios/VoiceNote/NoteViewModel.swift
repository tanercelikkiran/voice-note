import Foundation

struct NoteDto: Codable, Identifiable {
    let id: String
    let title: String
    let content: String
    let updated_at: String
}

class NoteViewModel: ObservableObject {
    @Published var notes: [NoteDto] = []
    @Published var searchQuery: String = ""
    @Published var errorMessage: String?

    private let decoder = JSONDecoder()

    init() {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let notesDir = docs.appendingPathComponent("voice-notes")
        try? FileManager.default.createDirectory(at: notesDir, withIntermediateDirectories: true)
        vn_storage_init(notesDir.path)
        loadNotes()
    }

    func loadNotes() {
        if searchQuery.isEmpty {
            guard let json = vn_list_notes() else {
                notes = []
                return
            }
            defer { vn_free_string(json) }
            notes = parseNotes(from: String(cString: json))
        } else {
            guard let json = vn_search_notes(searchQuery) else {
                notes = []
                return
            }
            defer { vn_free_string(json) }
            notes = parseNotes(from: String(cString: json))
        }
    }

    func getNote(id: String) -> NoteDto? {
        guard let json = vn_get_note(id) else { return nil }
        defer { vn_free_string(json) }
        return parseNote(from: String(cString: json))
    }

    func saveNote(id: String?, title: String, content: String) -> Bool {
        if let id = id {
            guard let json = vn_update_note(id, title, content) else { return false }
            defer { vn_free_string(json) }
            loadNotes()
            return true
        } else {
            guard let json = vn_save_note(title, content) else { return false }
            defer { vn_free_string(json) }
            loadNotes()
            return true
        }
    }

    func deleteNote(id: String) -> Bool {
        let result = vn_delete_note(id)
        if result == 0 {
            loadNotes()
            return true
        }
        return false
    }

    private func parseNotes(from json: String) -> [NoteDto] {
        guard let data = json.data(using: .utf8) else { return [] }
        return (try? decoder.decode([NoteDto].self, from: data)) ?? []
    }

    private func parseNote(from json: String) -> NoteDto? {
        guard let data = json.data(using: .utf8) else { return nil }
        return try? decoder.decode(NoteDto.self, from: data)
    }
}
