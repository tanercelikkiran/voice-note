use anyhow::Context;
use llama_cpp_rs::options::{ModelOptions, PredictOptions};
use llama_cpp_rs::LLama;
use std::sync::Mutex;
use voice_note_core::types::NoteAction;

const SYSTEM_PROMPT: &str = "\
You are a voice note parser. You have TWO functions available:

function new_note(title: string, content: string)
  Create a new note. title: short descriptive title (max 8 words, Title Case).
  content: clean markdown list. Remove filler words (um, uh, like). Fix grammar.

function append_to_note(existing_title: string, content: string)
  Add content to an existing note. existing_title: the note title to find.
  content: new items to add as markdown list.

Rules:
- User says \"note: groceries - milk, eggs\" -> new_note(title=\"Groceries\", content=\"- Milk\n- Eggs\")
- User says \"note: add to groceries - butter\" -> append_to_note(existing_title=\"Groceries\", content=\"- Butter\")
- Default to new_note unless user explicitly says \"add to\", \"append to\", or \"update\" referring to an existing note.
- User starts with \"note:\" prefix - strip it before processing.

Return ONLY a JSON object with \"action\", and the relevant fields. Never return extra text.";

// ---------------------------------------------------------------------------
// Part 1: Rule-based fallback parser
// ---------------------------------------------------------------------------

/// Try to parse transcript with simple pattern matching.
/// Returns None if no pattern matches (caller should fall through to FunctionGemma).
fn parse_with_rules(transcript: &str) -> Option<NoteAction> {
    let text = transcript.trim();
    let lower = text.to_lowercase();

    // Check for "note:" or "note " prefix using lowered text.
    // Strip from original text to preserve casing.
    let had_prefix = lower.starts_with("note:") || lower.starts_with("note ");
    let body = if lower.starts_with("note: ") {
        &text[6..]
    } else if lower.starts_with("note:") {
        &text[5..]
    } else if lower.starts_with("note ") {
        &text[5..]
    } else {
        text
    };
    let body = body.trim();
    let body_lower = body.to_lowercase();

    // "add to <title> - <content>" or "append to <title> - <content>"
    let append_patterns = ["add to ", "append to ", "update ", "add more to "];
    for pattern in &append_patterns {
        if body_lower.starts_with(pattern) {
            let rest = &body[pattern.len()..];
            let parts: Vec<&str> = rest.splitn(2, " - ").collect();
            let existing_title = parts[0].trim().to_string();
            let content = parts
                .get(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            if !existing_title.is_empty() {
                return Some(NoteAction::Append {
                    existing_title,
                    content: format!("- {}", content.trim_start_matches('-').trim()),
                });
            }
        }
    }

    // "new note <title> - <content>" or just "<title> - <content>"
    let new_patterns = ["new note ", "new ", "create ", "make a note "];
    let mut effective_body = body;
    let mut had_new_pattern = false;
    for pattern in &new_patterns {
        if body_lower.starts_with(pattern) {
            effective_body = &body[pattern.len()..];
            had_new_pattern = true;
            break;
        }
    }

    let parts: Vec<&str> = effective_body.splitn(2, " - ").collect();
    let title = parts[0].trim().to_string();
    let content = parts
        .get(1)
        .map(|s| {
            let c = s.trim();
            if c.contains(',') && !c.starts_with('-') {
                c.split(',')
                    .map(|item| format!("- {}", item.trim()))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else if !c.starts_with('-') {
                format!("- {}", c)
            } else {
                c.to_string()
            }
        })
        .unwrap_or_default();

    // Only return a New action if there's explicit structure evidence:
    // a "note:" prefix, a new/create keyword, or a " - " separator.
    if !title.is_empty() && (had_prefix || had_new_pattern || effective_body.contains(" - ")) {
        Some(NoteAction::New { title, content })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Part 2: FunctionGemma NLU client
// ---------------------------------------------------------------------------

/// Local NLU client using FunctionGemma 270M via llama.cpp.
///
/// Uses a two-stage approach:
/// 1. Fast rule-based parser for structured input (e.g., "note: groceries - milk, eggs")
/// 2. Falls back to FunctionGemma 270M for messy/freeform speech
pub struct NluClient {
    model: Option<Mutex<LLama>>,
}

// SAFETY: LLama wraps an exclusive-owned C heap pointer with no thread affinity.
// The Mutex ensures only one thread accesses the model at a time.
unsafe impl Send for NluClient {}
unsafe impl Sync for NluClient {}

impl NluClient {
    /// Load FunctionGemma model from GGUF file path.
    /// Returns Self even if model fails to load -- caller should fall back to rules.
    pub fn new(model_path: Option<&str>) -> Self {
        let model = model_path.and_then(|path| {
            let opts = ModelOptions {
                context_size: 2048,
                n_batch: 512,
                ..Default::default()
            };
            match LLama::new(path.to_string(), &opts) {
                Ok(m) => {
                    tracing::info!("FunctionGemma model loaded (270M params, ~170MB)");
                    Some(Mutex::new(m))
                }
                Err(e) => {
                    tracing::warn!(
                        "FunctionGemma not available ({}), using rule-based parser only",
                        e
                    );
                    None
                }
            }
        });
        Self { model }
    }

    /// Check if FunctionGemma is loaded.
    pub fn is_available(&self) -> bool {
        self.model.is_some()
    }

    /// Parse transcribed text into a NoteAction.
    /// Tries rule-based parser first (fast, zero-cost).
    /// Falls back to FunctionGemma for messy/freeform speech.
    pub fn parse(&self, transcript: &str) -> anyhow::Result<NoteAction> {
        // 1. Try rule-based parser first.
        if let Some(action) = parse_with_rules(transcript) {
            tracing::info!("Rule-based parser matched: {:?}", action);
            return Ok(action);
        }

        // 2. Fall through to FunctionGemma.
        let model = self.model.as_ref().ok_or_else(|| {
            anyhow::anyhow!(
                "No NLU model available and rule parser didn't match. Transcript: '{}'",
                transcript
            )
        })?;

        let prompt = build_prompt(transcript);

        let predict_opts = PredictOptions {
            tokens: 256,
            temperature: 0.1,
            top_p: 0.95,
            stop_prompts: vec!["<end_of_turn>".to_string()],
            threads: 4,
            ..Default::default()
        };

        let model = model.lock().unwrap();
        let response = model
            .predict(prompt, predict_opts)
            .map_err(|e| anyhow::anyhow!("FunctionGemma inference failed: {}", e))?;

        let json_str = extract_json(&response)?;
        let action = parse_functiongemma_output(json_str)?;

        tracing::info!("FunctionGemma NLU parsed: {:?}", action);
        Ok(action)
    }
}

// ---------------------------------------------------------------------------
// Part 3: Helper functions
// ---------------------------------------------------------------------------

/// Parse FunctionGemma output -- handles both function-call and raw JSON formats.
fn parse_functiongemma_output(json_str: &str) -> anyhow::Result<NoteAction> {
    // Try function-call format: {"name":"new_note","arguments":{"title":"X","content":"Y"}}
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
        if let Some(name) = v.get("name").and_then(|n| n.as_str()) {
            let args = v.get("arguments").cloned().unwrap_or(serde_json::Value::Null);
            if name == "new_note" {
                return Ok(NoteAction::New {
                    title: args
                        .get("title")
                        .and_then(|t| t.as_str())
                        .unwrap_or("Untitled")
                        .to_string(),
                    content: args
                        .get("content")
                        .and_then(|c| c.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            } else if name == "append_to_note" {
                return Ok(NoteAction::Append {
                    existing_title: args
                        .get("existing_title")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string(),
                    content: args
                        .get("content")
                        .and_then(|c| c.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
    }

    // Try raw NoteAction JSON format: {"action":"new","title":"X","content":"Y"}
    // or {"action":"append","existing_title":"X","content":"Y"}
    let action: NoteAction = serde_json::from_str(json_str).context(
        "Failed to parse NLU output -- neither function-call nor raw JSON format matched",
    )?;
    Ok(action)
}

/// Check if a JSON object string is complete (balanced braces).
#[allow(dead_code)]
fn is_json_complete(s: &str) -> bool {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for c in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' && in_string {
            escaped = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
        }
    }
    depth == 0 && s.contains('}')
}

/// Extract JSON object from model output.
fn extract_json(text: &str) -> anyhow::Result<&str> {
    let start = text.find('{').context("No JSON object found in response")?;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in text[start..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' && in_string {
            escaped = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return Ok(&text[start..=start + i]);
            }
        }
    }
    anyhow::bail!("Incomplete JSON — no matching closing brace")
}

/// Build the chat prompt for FunctionGemma.
fn build_prompt(transcript: &str) -> String {
    format!(
        "<bos><start_of_turn>user\n{}\n\nUser said: \"{}\"<end_of_turn>\n<start_of_turn>model\n",
        SYSTEM_PROMPT, transcript
    )
}

// Test-only helpers for integration tests.
#[doc(hidden)]
pub fn build_prompt_for_test(transcript: &str) -> String {
    build_prompt(transcript)
}

#[doc(hidden)]
pub fn extract_json_for_test(text: &str) -> anyhow::Result<String> {
    extract_json(text).map(|s| s.to_string())
}

#[doc(hidden)]
pub fn parse_rules_for_test(transcript: &str) -> Option<NoteAction> {
    parse_with_rules(transcript)
}

// ---------------------------------------------------------------------------
// Part 4: Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // --- Rule parser tests ---

    #[test]
    fn test_new_note_simple() {
        let action = parse_with_rules("note: groceries - milk, eggs, bread").unwrap();
        match action {
            NoteAction::New { title, content } => {
                assert_eq!(title, "groceries");
                assert!(content.contains("milk"));
                assert!(content.contains("eggs"));
            }
            _ => panic!("Expected New"),
        }
    }

    #[test]
    fn test_append() {
        let action = parse_with_rules("note: add to groceries - butter").unwrap();
        match action {
            NoteAction::Append {
                existing_title,
                content,
            } => {
                assert_eq!(existing_title, "groceries");
                assert!(content.contains("butter"));
            }
            _ => panic!("Expected Append"),
        }
    }

    #[test]
    fn test_no_match() {
        assert!(parse_with_rules("blah blah random speech").is_none());
    }

    // --- JSON helper tests ---

    #[test]
    fn test_is_json_complete_simple() {
        assert!(is_json_complete(
            r#"{"action":"new","title":"X","content":"Y"}"#
        ));
        assert!(!is_json_complete(r#"{"action":"new","title":"X","content":"Y"#));
    }

    #[test]
    fn test_extract_json() {
        let text = r#"pre {"action":"new","title":"Test"} post"#;
        let json = extract_json(text).unwrap();
        assert!(json.starts_with('{'));
        assert!(json.ends_with('}'));
    }

    #[test]
    fn test_build_prompt() {
        let prompt = build_prompt("buy milk");
        assert!(prompt.contains("buy milk"));
        assert!(prompt.contains("voice note parser"));
    }

    #[test]
    fn test_parse_functiongemma_function_call_format() {
        let json = r#"{"name":"new_note","arguments":{"title":"Groceries","content":"- Milk\n- Eggs"}}"#;
        let action = parse_functiongemma_output(json).unwrap();
        match action {
            NoteAction::New { title, content } => {
                assert_eq!(title, "Groceries");
                assert!(content.contains("Milk"));
            }
            _ => panic!("Expected New"),
        }
    }

    #[test]
    fn test_parse_functiongemma_raw_format() {
        let json = r#"{"action":"append","existing_title":"Groceries","content":"- Butter"}"#;
        let action = parse_functiongemma_output(json).unwrap();
        match action {
            NoteAction::Append {
                existing_title,
                content,
            } => {
                assert_eq!(existing_title, "Groceries");
                assert!(content.contains("Butter"));
            }
            _ => panic!("Expected Append"),
        }
    }
}
