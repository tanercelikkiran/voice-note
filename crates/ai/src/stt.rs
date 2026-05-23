use anyhow::Context;
use reqwest::Client;
use std::time::Duration;

/// Speech-to-text client using Deepgram API.
pub struct SttClient {
    client: Client,
    api_key: String,
    /// Deepgram model (e.g., "nova-3" or "base").
    model: String,
    /// Base URL.
    base_url: String,
}

impl SttClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("Failed to build HTTP client"),
            api_key,
            model: "nova-3".into(),
            base_url: "https://api.deepgram.com/v1".into(),
        }
    }

    /// Transcribe PCM i16 audio to text.
    /// `samples` is mono i16 PCM at `sample_rate` Hz.
    pub async fn transcribe(
        &self,
        samples: &[i16],
        sample_rate: u32,
    ) -> anyhow::Result<String> {
        // Convert i16 PCM to little-endian bytes.
        let audio_bytes: Vec<u8> = samples
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();

        let url = format!(
            "{}/listen?model={}&encoding=linear16&sample_rate={}&language=en&smart_format=true&punctuate=true",
            self.base_url, self.model, sample_rate
        );

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Token {}", self.api_key))
            .header("Content-Type", "audio/linear16")
            .body(audio_bytes)
            .send()
            .await
            .context("Failed to send audio to STT service")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("STT API error ({}): {}", status, body);
        }

        let json: serde_json::Value = response.json().await?;
        let transcript = json["results"]["channels"][0]["alternatives"][0]["transcript"]
            .as_str()
            .context("Missing transcript in STT response")?
            .to_string();

        tracing::info!("STT transcript: {}", transcript);
        Ok(transcript)
    }
}
