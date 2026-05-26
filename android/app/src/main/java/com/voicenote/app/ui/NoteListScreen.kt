package com.voicenote.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.voicenote.app.bridge.RustBridge
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class NoteDto(
    val id: String,
    val title: String,
    val content: String,
    val updated_at: String
)

@Composable
fun NoteListScreen(onNoteClick: (String) -> Unit, onNewNote: () -> Unit) {
    var notes by remember { mutableStateOf<List<NoteDto>>(emptyList()) }
    var searchQuery by remember { mutableStateOf("") }

    LaunchedEffect(searchQuery) {
        val json = if (searchQuery.isBlank()) {
            RustBridge.listNotes()
        } else {
            RustBridge.searchNotes(searchQuery)
        }
        notes = json?.let {
            try { Json.decodeFromString<List<NoteDto>>(it) } catch (_: Exception) { emptyList() }
        } ?: emptyList()
    }

    Column(modifier = Modifier.fillMaxSize()) {
        OutlinedTextField(
            value = searchQuery,
            onValueChange = { searchQuery = it },
            label = { Text("Search") },
            modifier = Modifier.fillMaxWidth().padding(8.dp),
            singleLine = true
        )

        FloatingActionButton(
            onClick = onNewNote,
            modifier = Modifier.padding(8.dp)
        ) {
            Text("+")
        }

        LazyColumn(modifier = Modifier.fillMaxSize()) {
            if (notes.isEmpty()) {
                item {
                    Text(
                        "No notes yet. Create one or use voice.",
                        modifier = Modifier.padding(16.dp)
                    )
                }
            }
            items(notes) { note ->
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp, vertical = 4.dp)
                        .clickable { onNoteClick(note.id) }
                ) {
                    Column(modifier = Modifier.padding(12.dp)) {
                        Text(note.title, style = MaterialTheme.typography.titleMedium)
                        Text(
                            note.updated_at,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
            }
        }
    }
}
