use anyhow::Context;
use reqwest::Client;
use serde_json::json;
use std::time::Duration;
use voice_note_core::types::NoteAction;

/// NLU client using Anthropic Claude API.
pub struct NluClient {
    client: Client,
    api_key: String,
    model: String,
}

/// Response from Claude — we extract JSON from the text response.
#[derive(serde::Deserialize)]
struct ClaudeMessage {
    content: Vec<ClaudeContent>,
}

#[derive(serde::Deserialize)]
struct ClaudeContent {
    text: String,
}

impl NluClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(15))
                .build()
                .expect("Failed to build HTTP client"),
            api_key,
            model: "claude-sonnet-4-6".into(),
        }
    }

    /// Parse transcribed text into a NoteAction.
    pub async fn parse(&self, transcript: &str) -> anyhow::Result<NoteAction> {
        let system_prompt = r#"You are a voice note parser. Analyze the user's spoken text and return ONLY valid JSON.

Rules:
- If the user is creating a NEW standalone note, use action "new".
  - title: short descriptive title (max 8 words)
  - content: clean, well-formatted markdown of the note body. Remove filler words ("um", "uh", "like"). Fix grammar. Preserve all facts.

- If the user is ADDING to an existing note, use action "append".
  - existing_title: the title of the note to append to (match what was said, don't invent)
  - content: the new content to add (formatted markdown)

- Default to "new" unless the user explicitly says "add to", "append to", "update", or mentions an existing note name.

Examples:
"Note: buy groceries - milk, eggs, bread" →
{"action": "new", "title": "Groceries", "content": "- Milk\n- Eggs\n- Bread"}

"Note: add to groceries - also get butter" →
{"action": "append", "existing_title": "Groceries", "content": "- Butter"}

"Note: meeting with John tomorrow at 3pm about the Q2 budget" →
{"action": "new", "title": "Meeting with John", "content": "Meeting with John tomorrow at 3pm about Q2 budget."}

Return ONLY the JSON object, no other text."#;

        let body = json!({
            "model": self.model,
            "max_tokens": 512,
            "system": system_prompt,
            "messages": [
                {
                    "role": "user",
                    "content": transcript
                }
            ]
        });

        let response = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to call Claude API")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Claude API error ({}): {}", status, body);
        }

        let msg: ClaudeMessage = response.json().await?;
        let text = msg
            .content
            .first()
            .context("Empty Claude response")?
            .text
            .trim()
            .to_string();

        // Claude may wrap JSON in ```json fences — strip them.
        let json_str = text
            .trim()
            .strip_prefix("```json")
            .or_else(|| text.trim().strip_prefix("```"))
            .map(|s| s.strip_suffix("```").unwrap_or(s))
            .map(|s| s.trim())
            .unwrap_or(&text);

        let action: NoteAction = serde_json::from_str(json_str)
            .context("Failed to parse Claude response as NoteAction")?;

        tracing::info!("NLU parsed action: {:?}", action);
        Ok(action)
    }
}
