package com.voicenote.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.voicenote.app.bridge.RustBridge
import com.voicenote.app.ui.VoiceNoteApp
import java.io.File

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val notesDir = File(filesDir, "notes").also { it.mkdirs() }
        RustBridge.storageInit(notesDir.absolutePath)

        setContent {
            VoiceNoteApp()
        }
    }
}
