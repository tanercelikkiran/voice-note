package com.voicenote.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.voicenote.app.bridge.RustBridge
import kotlinx.serialization.json.Json

@Composable
fun NoteEditScreen(noteId: String, onSaved: () -> Unit, onDeleted: () -> Unit) {
    var title by remember { mutableStateOf("") }
    var content by remember { mutableStateOf("") }
    var isNew by remember { mutableStateOf(noteId == "new") }
    var errorMsg by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(noteId) {
        if (noteId != "new") {
            val json = RustBridge.getNote(noteId)
            val note = json?.let {
                try { Json.decodeFromString<NoteDto>(it) } catch (_: Exception) { null }
            }
            if (note != null) {
                title = note.title
                content = note.content
            }
        }
    }

    Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
        OutlinedTextField(
            value = title,
            onValueChange = { title = it },
            label = { Text("Title") },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true
        )

        Spacer(modifier = Modifier.height(8.dp))

        OutlinedTextField(
            value = content,
            onValueChange = { content = it },
            label = { Text("Content (markdown)") },
            modifier = Modifier.fillMaxWidth().weight(1f),
            minLines = 10
        )

        errorMsg?.let {
            Text(it, color = MaterialTheme.colorScheme.error)
        }

        Spacer(modifier = Modifier.height(8.dp))

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onClick = {
                if (title.isBlank()) {
                    errorMsg = "Title is required."
                    return@Button
                }
                val result = if (isNew) {
                    RustBridge.saveNote(title, content)
                } else {
                    RustBridge.updateNote(noteId, title, content)
                }
                if (result != null) {
                    onSaved()
                } else {
                    errorMsg = "Failed to save note."
                }
            }) {
                Text("Save")
            }

            if (!isNew) {
                Button(
                    onClick = {
                        if (RustBridge.deleteNote(noteId) == 0) {
                            onDeleted()
                        } else {
                            errorMsg = "Failed to delete."
                        }
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.error
                    )
                ) {
                    Text("Delete")
                }
            }
        }
    }
}
