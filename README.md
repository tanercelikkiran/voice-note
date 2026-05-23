# Voice Note

Cross-platform background voice note app. Say "note" to capture thoughts hands-free.

## How It Works

1. Runs silently in the background
2. Listens for the wake word "note"
3. Records your utterance
4. Transcribes via Deepgram STT
5. Parses intent via Claude (new note vs append to existing)
6. Saves as markdown in your documents folder

## Setup

1. Get API keys:
   - Deepgram: https://console.deepgram.com (free tier: 200 hours/month)
   - Anthropic: https://console.anthropic.com
2. Set keys via config file at:
   - Windows: `%APPDATA%/voice-note/config.toml`
   - macOS: `~/Library/Application Support/voice-note/config.toml`
   - Linux: `~/.config/voice-note/config.toml`

   ```toml
   deepgram_api_key = "your-key"
   anthropic_api_key = "your-key"
   ```

3. Build: `cargo build --release`
4. Run: `./target/release/voice-note`

## Usage

- Say "Note: buy groceries - milk, eggs, bread" → creates new note "Groceries"
- Say "Note: add to groceries - also get butter" → appends to "Groceries"
- Press Ctrl+C to exit

## Notes Location

All notes saved as markdown files:
- Windows: `Documents/voice-notes/`
- macOS: `~/Documents/voice-notes/`
- Linux: `~/Documents/voice-notes/`

## Configuration

| Key | Default | Description |
|-----|---------|-------------|
| `deepgram_api_key` | (required) | Deepgram API key |
| `anthropic_api_key` | (required) | Anthropic API key |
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
