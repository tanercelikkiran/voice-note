use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn, error};
use voice_note_ai::nlu::NluClient;
use voice_note_ai::stt::SttClient;
use voice_note_audio::capturer::{CaptureConfig, CpalCapturer};
use voice_note_audio::vad::Vad;
use voice_note_audio::wakeword::WakeWordDetector;
use voice_note_core::types::{AppState, WakeWordResult};
use voice_note_storage::manager::NoteManager;

use crate::config::AppConfig;

/// Main orchestrator. Owns all subsystems and runs the voice→note pipeline.
pub struct Orchestrator {
    config: Arc<AppConfig>,
    state: AppState,
    capturer: CpalCapturer,
    vad: Vad,
    stt: Arc<SttClient>,
    nlu: Arc<NluClient>,
    storage: Arc<Mutex<NoteManager>>,
}

impl Orchestrator {
    /// Create a new orchestrator from configuration.
    pub async fn new(config: AppConfig) -> anyhow::Result<Self> {
        let sample_rate = config.sample_rate;
        let capturer = CpalCapturer::new(CaptureConfig {
            sample_rate,
            ..Default::default()
        })?;

        let vad = Vad::new(config.vad_threshold, config.silence_frames);

        let stt = SttClient::new(
            config
                .whisper_model_path
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid whisper model path"))?,
        )?;

        let gemma_path = if config.use_local_nlu {
            config.gemma_model_path.as_ref().and_then(|p| p.to_str())
        } else {
            None
        };
        let nlu = NluClient::new(gemma_path);
        if !nlu.is_available() && config.use_local_nlu {
            tracing::warn!(
                "FunctionGemma not available — using rule-based parser only. \
                 Set use_local_nlu=false in config to suppress this warning."
            );
        }

        let storage = NoteManager::new(config.notes_dir.clone()).await?;

        Ok(Self {
            config: Arc::new(config),
            state: AppState::Idle,
            capturer,
            vad,
            stt: Arc::new(stt),
            nlu: Arc::new(nlu),
            storage: Arc::new(Mutex::new(storage)),
        })
    }

    /// Start the main loop. Blocks forever (or until stop is called).
    pub async fn run(&mut self) -> anyhow::Result<()> {
        info!("Starting voice note orchestrator...");
        self.capturer.start()?;

        let sample_rate = self.capturer.sample_rate();
        let mut wake_detector = WakeWordDetector::new(sample_rate);
        let mut recording_buffer: Vec<i16> = Vec::new();
        let mut silence_counter: usize = 0;
        // 100ms chunks at default config (1600 samples / 16000 Hz = 0.1s)
        let silence_threshold = (self.config.silence_timeout_secs * 10.0) as usize;

        self.set_state(AppState::Listening);

        loop {
            let chunk = match self.capturer.next_chunk().await {
                Some(c) => c,
                None => {
                    warn!("Audio capture stopped unexpectedly");
                    break;
                }
            };

            match self.state {
                AppState::Listening => {
                    let speaking = self.vad.process(&chunk.samples);

                    if speaking {
                        wake_detector.feed(&chunk);

                        if wake_detector.is_ready() {
                            self.set_state(AppState::Processing);
                            let (audio, _rate) = wake_detector.take_audio();

                            // Whisper is CPU-bound — run in spawn_blocking.
                            let audio_for_stt = audio.clone();
                            let stt = Arc::clone(&self.stt);
                            match tokio::task::spawn_blocking(move || {
                                stt.transcribe(&audio_for_stt)
                            })
                            .await
                            {
                                Ok(Ok(transcript)) => {
                                    match wake_detector.check_transcript(&transcript) {
                                        WakeWordResult::Detected => {
                                            info!("Wake word 'note' detected");
                                            recording_buffer = audio;
                                            silence_counter = 0;
                                            self.set_state(AppState::Recording);
                                        }
                                        _ => {
                                            wake_detector.reset();
                                            self.set_state(AppState::Listening);
                                        }
                                    }
                                }
                                Ok(Err(e)) => {
                                    error!("STT error during wake word check: {}", e);
                                    wake_detector.reset();
                                    self.set_state(AppState::Listening);
                                }
                                Err(join_err) => {
                                    error!("STT spawn_blocking panic: {}", join_err);
                                    wake_detector.reset();
                                    self.set_state(AppState::Listening);
                                }
                            }
                        }
                    } else {
                        tokio::task::yield_now().await;
                    }
                }

                AppState::Recording => {
                    recording_buffer.extend_from_slice(&chunk.samples);
                    let speaking = self.vad.process(&chunk.samples);

                    if !speaking {
                        silence_counter += 1;
                        if silence_counter >= silence_threshold {
                            info!("Recording complete ({} samples)", recording_buffer.len());
                            self.set_state(AppState::Processing);

                            let audio = std::mem::take(&mut recording_buffer);
                            silence_counter = 0;

                            match self.process_utterance(&audio).await {
                                Ok(()) => {
                                    info!("Utterance processed successfully");
                                }
                                Err(e) => {
                                    error!("Failed to process utterance: {}", e);
                                }
                            }

                            wake_detector.reset();
                            self.vad.reset();
                            self.set_state(AppState::Listening);
                        }
                    } else {
                        silence_counter = 0;
                    }
                }

                AppState::Processing => {
                    warn!("Orchestrator in unexpected Processing state, resetting");
                    wake_detector.reset();
                    self.vad.reset();
                    self.set_state(AppState::Listening);
                }

                AppState::Saving | AppState::Idle | AppState::Error => {
                    tokio::task::yield_now().await;
                }
            }
        }

        Ok(())
    }

    /// Process a full utterance: STT → NLU → storage.
    async fn process_utterance(&mut self, audio: &[i16]) -> anyhow::Result<()> {
        let audio_clone = audio.to_vec();
        let stt = Arc::clone(&self.stt);
        let transcript = tokio::task::spawn_blocking(move || {
            stt.transcribe(&audio_clone)
        })
        .await??;

        if transcript.trim().is_empty() {
            info!("Empty transcript, skipping");
            return Ok(());
        }

        let transcript_clone = transcript.clone();
        let nlu = Arc::clone(&self.nlu);
        let action = tokio::task::spawn_blocking(move || {
            nlu.parse(&transcript_clone)
        })
        .await??;

        self.set_state(AppState::Saving);
        {
            let mut storage = self.storage.lock().await;

            match action {
                voice_note_core::types::NoteAction::New { title, content } => {
                    let note = storage.save_new(&title, &content).await?;
                    info!("Created note: {} ({})", note.title, note.id);
                }
                voice_note_core::types::NoteAction::Append {
                    existing_title,
                    content,
                } => {
                    match storage.append_to(&existing_title, &content).await {
                        Ok(note) => {
                            info!("Appended to note: {}", note.title);
                        }
                        Err(e) => {
                            warn!("Append failed ({}), creating new note", e);
                            let note = storage.save_new(&existing_title, &content).await?;
                            info!("Created note: {}", note.title);
                        }
                    }
                }
            }
        }
        self.set_state(AppState::Listening);
        Ok(())
    }

    fn set_state(&mut self, new_state: AppState) {
        let old = self.state;
        self.state = new_state;
        info!("State: {:?} -> {:?}", old, new_state);
    }

    /// Stop the orchestrator.
    pub fn stop(&mut self) {
        info!("Stopping orchestrator...");
        self.capturer.stop();
        self.set_state(AppState::Idle);
    }
}
