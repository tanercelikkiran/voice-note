# Offline Model Setup

Voice Note uses two local models + rule-based fallback. Download once, works everywhere offline.

## Quick Setup

### Linux/macOS

```bash
mkdir -p ~/.local/share/voice-note

# 1. Whisper tiny (75MB) — speech-to-text (REQUIRED)
curl -L https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin \
  -o ~/.local/share/voice-note/ggml-tiny.en.bin

# 2. FunctionGemma 270M (~170MB) — NLU understanding (OPTIONAL, can use rules only)
curl -L https://huggingface.co/unsloth/functiongemma-270m-it-GGUF/resolve/main/functiongemma-270m-it-Q4_K_M.gguf \
  -o ~/.local/share/voice-note/functiongemma-270m-Q4_K_M.gguf
```

### Windows PowerShell

```powershell
New-Item -ItemType Directory -Force "$env:APPDATA/voice-note"

# 1. Whisper tiny (75MB) — REQUIRED
curl -L https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin `
  -o "$env:APPDATA/voice-note/ggml-tiny.en.bin"

# 2. FunctionGemma 270M (~170MB) — OPTIONAL
curl -L https://huggingface.co/unsloth/functiongemma-270m-it-GGUF/resolve/main/functiongemma-270m-it-Q4_K_M.gguf `
  -o "$env:APPDATA/voice-note/functiongemma-270m-Q4_K_M.gguf"
```

## Model Sizes

| Model | Size | Required? | Purpose |
|-------|------|-----------|---------|
| `ggml-tiny.en.bin` | 75MB | Yes | Speech-to-text |
| `ggml-base.en.bin` | 142MB | No (alt) | Better STT accuracy |
| `functiongemma-270m-Q4_K_M.gguf` | ~170MB | No | NLU understanding |
| Rule-based parser | 0MB | Built-in | NLU fallback |

## Total: ~250MB with both models, ~75MB with Whisper only + rules

## Platform Support

Same GGUF/GGLM files work on:
- Windows (CPU)
- macOS (CPU + Metal GPU)
- Linux (CPU + CUDA/Vulkan)
- Android (NDK cross-compile)
- iOS (cross-compile, CoreML)
- Raspberry Pi 5 (4GB+)
- Raspberry Pi 4 (2GB+)
- Any device with 1GB+ RAM (rules-only mode)

## Configuration

Edit the config file:
- Windows: `%APPDATA%/voice-note/config.toml`
- macOS: `~/Library/Application Support/voice-note/config.toml`
- Linux: `~/.config/voice-note/config.toml`

```toml
# Required
whisper_model_path = "/path/to/ggml-tiny.en.bin"

# Optional — remove or set use_local_nlu=false to use rules only
gemma_model_path = "/path/to/functiongemma-270m-Q4_K_M.gguf"
use_local_nlu = true

notes_dir = "~/Documents/voice-notes"
```

## Zero-Model NLU Mode (Rules Only)

For devices with <1GB RAM (Raspberry Pi Zero, old phones):

```toml
whisper_model_path = "/path/to/ggml-tiny.en.bin"  # still needed for STT
use_local_nlu = false  # rule-based parser only, 0MB extra
```

The rule-based parser handles structured commands like "note: shopping - milk, eggs" and "note: add to shopping - bread". It won't handle messy freeform speech, but covers 90% of voice note use cases.

## Build Requirements

Building from source requires:
- Rust toolchain (rustup)
- C/C++ compiler (MSVC on Windows, GCC/Clang on Linux/macOS)
- LLVM/clang for bindgen (included with MSVC on Windows)

Pre-built binaries will be available in future releases, removing the C++ toolchain requirement.
