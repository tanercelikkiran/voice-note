import SwiftUI

@main
struct VoiceNoteApp: App {
    @StateObject private var viewModel = NoteViewModel()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(viewModel)
        }
    }
}
