package com.voicenote.app.bridge

object RustBridge {
    init {
        System.loadLibrary("voice_note_mobile")
    }

    // VAD
    external fun vadInit(threshold: Double, hangoverFrames: Int): Int
    external fun vadProcess(samples: ShortArray, len: Int): Int
    external fun vadReset()

    // NLU
    external fun parseRules(transcript: String): String?

    // Storage
    external fun storageInit(dir: String): Int
    external fun saveNote(title: String, content: String): String?
    external fun updateNote(id: String, title: String, content: String): String?
    external fun deleteNote(id: String): Int
    external fun listNotes(): String?
    external fun searchNotes(query: String): String?
    external fun getNote(id: String): String?

    // Memory
    external fun freeString(ptr: Long)
}
