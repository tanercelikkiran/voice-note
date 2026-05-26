use voice_note_core::types::NoteAction;
use voice_note_storage::manager::NoteManager;

/// Test that NoteManager can save and find notes.
#[tokio::test]
async fn test_note_manager_save_and_find() {
    let dir = std::env::temp_dir().join("voice-note-test-save");
    let _ = std::fs::remove_dir_all(&dir);

    let mut manager = NoteManager::new(dir.clone()).await.unwrap();

    let note = manager
        .save_new("Test Note", "Hello world content")
        .await
        .unwrap();

    assert_eq!(note.title, "Test Note");
    assert!(note.content.contains("Hello world"));

    // File is stored with UUID suffix, e.g. test-note-a1b2c3d4.md
    let mut entries = tokio::fs::read_dir(&dir).await.unwrap();
    let entry = entries.next_entry().await.unwrap().unwrap();
    let content = tokio::fs::read_to_string(entry.path()).await.unwrap();
    assert!(content.contains("# Test Note"));
    assert!(content.contains("Hello world"));

    let found = manager.list().await.unwrap();
    assert_eq!(found.len(), 1);

    let manager2 = NoteManager::new(dir.clone()).await.unwrap();
    let found2 = manager2.list().await.unwrap();
    assert_eq!(found2.len(), 1);

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn test_note_manager_append() {
    let dir = std::env::temp_dir().join("voice-note-test-append");
    let _ = std::fs::remove_dir_all(&dir);

    let mut manager = NoteManager::new(dir.clone()).await.unwrap();
    manager
        .save_new("Groceries", "- Milk\n- Eggs")
        .await
        .unwrap();

    let updated = manager
        .append_to("Groceries", "- Bread")
        .await
        .unwrap();

    assert!(updated.content.contains("Milk"));
    assert!(updated.content.contains("Bread"));

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn test_note_index_fuzzy_match() {
    let dir = std::env::temp_dir().join("voice-note-test-index");
    let _ = std::fs::remove_dir_all(&dir);

    let mut manager = NoteManager::new(dir.clone()).await.unwrap();
    manager
        .save_new("Meeting Notes", "Q2 budget discussion")
        .await
        .unwrap();
    manager
        .save_new("Shopping List", "Milk, eggs")
        .await
        .unwrap();

    assert!(manager.list().await.unwrap().len() == 2);

    manager.reload_index().await.unwrap();
    assert!(manager.list().await.unwrap().len() == 2);

    std::fs::remove_dir_all(&dir).ok();
}

/// Test NLU JSON deserialization directly.
#[test]
fn test_note_action_deser_new() {
    let json = r#"{"action":"new","title":"Groceries","content":"- Milk\n- Eggs"}"#;
    let action: NoteAction = serde_json::from_str(json).unwrap();
    match action {
        NoteAction::New { title, content } => {
            assert_eq!(title, "Groceries");
            assert_eq!(content, "- Milk\n- Eggs");
        }
        _ => panic!("Expected New action"),
    }
}

#[test]
fn test_note_action_deser_append() {
    let json = r#"{"action":"append","existing_title":"Groceries","content":"- Bread"}"#;
    let action: NoteAction = serde_json::from_str(json).unwrap();
    match action {
        NoteAction::Append {
            existing_title,
            content,
        } => {
            assert_eq!(existing_title, "Groceries");
            assert_eq!(content, "- Bread");
        }
        _ => panic!("Expected Append action"),
    }
}

/// Test VAD with real audio patterns.
#[test]
fn test_vad_with_varying_audio() {
    let mut vad = voice_note_audio::vad::Vad::new(0.05, 5);
    let silence = vec![0i16; 160];
    let soft = (0..160)
        .map(|i| (i as f64 * 0.001 * i16::MAX as f64) as i16)
        .collect::<Vec<_>>();
    let _loud = vec![20000i16; 160];

    for _ in 0..5 {
        assert!(!vad.process(&silence));
    }

    assert!(vad.process(&soft));

    assert!(vad.process(&silence));
    assert!(vad.is_speaking());

    for _ in 0..10 {
        vad.process(&silence);
    }
    assert!(!vad.is_speaking());
}

// --- Offline NLU tests (no model needed) ---

/// Test rule-based parser: new note.
#[test]
fn test_rule_parser_new_note() {
    let action = voice_note_ai::nlu::parse_rules_for_test("note: shopping - milk, eggs").unwrap();
    match action {
        voice_note_core::types::NoteAction::New { title, content } => {
            assert_eq!(title, "shopping");
            assert!(content.contains("milk"));
            assert!(content.contains("eggs"));
        }
        _ => panic!("Expected New"),
    }
}

/// Test rule-based parser: append.
#[test]
fn test_rule_parser_append() {
    let action =
        voice_note_ai::nlu::parse_rules_for_test("note: add to shopping - bread").unwrap();
    match action {
        voice_note_core::types::NoteAction::Append {
            existing_title,
            content,
        } => {
            assert_eq!(existing_title, "shopping");
            assert!(content.contains("bread"));
        }
        _ => panic!("Expected Append"),
    }
}

/// Test rule-based parser: no match for random text.
#[test]
fn test_rule_parser_no_match() {
    assert!(voice_note_ai::nlu::parse_rules_for_test("random gibberish blah").is_none());
}

/// Test FunctionGemma prompt contains transcript and function definitions.
#[test]
fn test_functiongemma_prompt_contains_transcript() {
    let prompt = voice_note_ai::nlu::build_prompt_for_test("buy milk");
    assert!(prompt.contains("buy milk"));
    assert!(prompt.contains("voice note parser"));
    assert!(prompt.contains("new_note"));
    assert!(prompt.contains("append_to_note"));
}

/// Test JSON extraction from model output.
#[test]
fn test_functiongemma_json_extraction() {
    let raw = "some text {\"action\":\"new\",\"title\":\"X\",\"content\":\"Y\"} more text";
    let json = voice_note_ai::nlu::extract_json_for_test(raw).unwrap();
    assert_eq!(
        json,
        "{\"action\":\"new\",\"title\":\"X\",\"content\":\"Y\"}"
    );
}

#[tokio::test]
async fn test_note_crud_full_cycle() {
    let dir = tempfile::tempdir().unwrap();
    let mut mgr = voice_note_storage::manager::NoteManager::new(dir.path().to_path_buf())
        .await
        .unwrap();

    // Create
    let note = mgr.save_new("Test Note", "Hello world").await.unwrap();

    // Get by ID
    let fetched = mgr.get_by_id(note.id).unwrap();
    assert_eq!(fetched.title, "Test Note");

    // Update
    let updated = mgr.update(note.id, "Updated Title", "New content").await.unwrap();
    assert_eq!(updated.title, "Updated Title");
    assert_eq!(updated.content, "New content");

    // Search (sync -- no .await!)
    let results = mgr.search("New content");
    assert_eq!(results.len(), 1);

    // Delete
    mgr.delete(note.id).await.unwrap();
    assert!(mgr.get_by_id(note.id).is_none());
}
