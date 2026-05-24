# Voice Note

Cross-platform background voice note app. Say "note" to capture thoughts hands-free. **Fully offline.** No API keys. No internet.

## How It Works

1. Runs silently in the background
2. Listens for the wake word "note"
3. Records your utterance
4. Transcribes via local Whisper STT (75MB model)
5. Parses intent (new note vs append to existing) — first via fast rule-based parser, then via FunctionGemma 270M NLU for messy speech
6. Saves as markdown in your documents folder

## Setup (Fully Offline — No API Keys)

1. Download models (one-time): see [MODEL_SETUP.md](MODEL_SETUP.md)
2. Install build deps: Rust + C/C++ compiler (see MODEL_SETUP.md)
3. Build: `cargo build --release`
4. Run: `./target/release/voice-note`
5. Say: "note: groceries - buy milk, eggs, bread"
6. Check: `~/Documents/voice-notes/` for your markdown note

Total installed size: ~250MB (whisper 75MB + FunctionGemma 170MB + binary ~5MB)
Minimal install: ~80MB (whisper only + rule-based parser)

## Usage

- Say "note: groceries - milk, eggs, bread" → creates new note "Groceries"
- Say "note: add to groceries - also get butter" → appends to "Groceries"
- Press Ctrl+C to exit

## Notes Location

All notes saved as markdown files:
- Windows: `Documents/voice-notes/`
- macOS: `~/Documents/voice-notes/`
- Linux: `~/Documents/voice-notes/`

## Architecture

| Component | Technology | Size |
|-----------|-----------|------|
| Audio capture | cpal (WASAPI/CoreAudio/ALSA) | ~1MB |
| Voice detection | Energy-based VAD | 0MB |
| Wake word | Whisper tiny STT | ~75MB |
| Speech-to-text | whisper-rs (whisper.cpp) | 75MB model |
| NLU (primary) | Rule-based pattern parser | 0MB |
| NLU (fallback) | FunctionGemma 270M via llama.cpp | ~170MB model |
| Storage | Markdown files on disk | ~0MB |

## Configuration

| Key | Default | Description |
|-----|---------|-------------|
| `whisper_model_path` | (required) | Path to whisper GGML model |
| `gemma_model_path` | (optional) | Path to FunctionGemma GGUF model |
| `use_local_nlu` | true | Set to false for rules-only NLU |
| `vad_threshold` | 0.02 | RMS energy threshold for voice detection |
| `silence_timeout_secs` | 1.5 | Seconds of silence before ending recording |
| `sample_rate` | 16000 | Audio sample rate in Hz |
| `notes_dir` | Documents/voice-notes | Where notes are stored |

## Platform Support

| Platform | Status | Notes |
|----------|--------|-------|
| Windows | MVP | WASAPI audio capture |
| macOS | MVP | CoreAudio capture |
| Linux | MVP | ALSA/PulseAudio capture |
| Android | Phase 3 | JNI wrapper + Oboe audio |
| iOS | Phase 3 | FFI wrapper + AudioUnit |
| Web | Phase 3 | WASM + Web Audio API |
