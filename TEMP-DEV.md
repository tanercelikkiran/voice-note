# Temporary Dev Setup

Installed for development on temporary PC (2026-05-26).

## Installed Dependencies

| Dependency | Install Method | Location |
|---|---|---|
| Rust 1.95.0 (stable-x86_64-pc-windows-gnu) | rustup | `%USERPROFILE%\.cargo\` |
| MinGW-w64 16.1.0 (WinLibs POSIX UCRT) | winget | `%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_...\mingw64\` |

## To Continue Developing

```
# MinGW tools must be on PATH. Either restart your shell, or:
export PATH="$USERPROFILE/AppData/Local/Microsoft/WinGet/Packages/BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe/mingw64/bin:$USERPROFILE/.cargo/bin:$PATH"

# Build
cargo build --release

# Run (requires API keys in config — see README.md)
./target/release/voice-note.exe
```

## Remove All Dependencies

When switching back to original computer:

### Step 1: Uninstall Rust
```
rustup self uninstall
```
This removes `.cargo/`, `.rustup/`, and all toolchains. Answer `y` to confirm.

### Step 2: Uninstall MinGW
```
winget uninstall --id=BrechtSanders.WinLibs.POSIX.UCRT --exact
```
Or via Windows Settings > Apps > Installed Apps > "WinLibs (POSIX threads, UCRT runtime)" > Uninstall.

### Step 3: Remove project directory
Delete `D:\Projects\voice-note\`.

### Step 4: Remove Rust config (if any left over)
```
rm -rf "$USERPROFILE/.cargo" "$USERPROFILE/.rustup"
```
Only needed if rustup self-uninstall missed anything.

### Clean verification
Open a new terminal and run:
```
rustup --version   # should fail (not found)
dlltool --version  # should fail (not found)
```
