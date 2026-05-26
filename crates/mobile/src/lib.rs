//! Voice Note Mobile — C FFI exports for Android (JNI) and iOS (C bridge).
//!
//! Exposes VAD, wake word detection, rule-based NLU, and note storage
//! as C-compatible functions callable from Kotlin/Swift.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{LazyLock, Mutex};

use voice_note_ai::nlu_rules::parse_with_rules;
use uuid::Uuid;
use voice_note_audio::vad::Vad;

static VAD: LazyLock<Mutex<Vad>> = LazyLock::new(|| Mutex::new(Vad::new(0.02, 5)));
static NOTES_DIR: LazyLock<Mutex<Option<String>>> = LazyLock::new(|| Mutex::new(None));

// ---------------------------------------------------------------------------
// VAD
// ---------------------------------------------------------------------------

/// Initialize VAD with threshold and hangover frames.
/// Called once on app startup. Returns 0 on success.
#[unsafe(no_mangle)]
pub extern "C" fn vn_vad_init(threshold: f64, hangover_frames: usize) -> i32 {
    *VAD.lock().unwrap() = Vad::new(threshold, hangover_frames);
    0
}

/// Process a frame of PCM i16 samples. Returns 1 if speech detected, 0 otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn vn_vad_process(samples: *const i16, len: usize) -> i32 {
    let samples = unsafe { std::slice::from_raw_parts(samples, len) };
    VAD.lock().unwrap().process(samples) as i32
}

/// Reset VAD state (call after detecting silence timeout).
#[unsafe(no_mangle)]
pub extern "C" fn vn_vad_reset() {
    VAD.lock().unwrap().reset();
}

// ---------------------------------------------------------------------------
// NLU (rule-based parser)
// ---------------------------------------------------------------------------

/// Parse text with rule-based parser.
/// Returns JSON string on success, or null if no pattern matched.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_parse_rules(transcript: *const c_char) -> *mut c_char {
    let text = match unsafe { CStr::from_ptr(transcript) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    match parse_with_rules(text) {
        Some(action) => {
            let json = serde_json::to_string(&action).unwrap_or_default();
            match CString::new(json) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        None => std::ptr::null_mut(),
    }
}

/// Free a string returned by vn_parse_rules.
#[unsafe(no_mangle)]
pub extern "C" fn vn_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)); }
    }
}

// ---------------------------------------------------------------------------
// Note Storage
// ---------------------------------------------------------------------------

/// Initialize note storage directory.
/// Returns 0 on success, -1 on error.
#[unsafe(no_mangle)]
pub extern "C" fn vn_storage_init(dir: *const c_char) -> i32 {
    let dir_str = match unsafe { CStr::from_ptr(dir) }.to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return -1,
    };
    *NOTES_DIR.lock().unwrap() = Some(dir_str);
    0
}

/// Save a new note. Returns note JSON or null on error.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_save_note(title: *const c_char, content: *const c_char) -> *mut c_char {
    let title = match unsafe { CStr::from_ptr(title) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let content = match unsafe { CStr::from_ptr(content) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return std::ptr::null_mut(),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return std::ptr::null_mut(),
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mut mgr) => match mgr.save_new(title, content).await {
                Ok(note) => {
                    let json = serde_json::to_string(&note).unwrap_or_default();
                    match CString::new(json) {
                        Ok(cs) => cs.into_raw(),
                        Err(_) => std::ptr::null_mut(),
                    }
                }
                Err(_) => std::ptr::null_mut(),
            },
            Err(_) => std::ptr::null_mut(),
        }
    })
}

/// List all notes. Returns JSON array string or null on error.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_list_notes() -> *mut c_char {
    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return std::ptr::null_mut(),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return std::ptr::null_mut(),
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mgr) => match mgr.list().await {
                Ok(notes) => {
                    let json = serde_json::to_string(&notes).unwrap_or_default();
                    match CString::new(json) {
                        Ok(cs) => cs.into_raw(),
                        Err(_) => std::ptr::null_mut(),
                    }
                }
                Err(_) => std::ptr::null_mut(),
            },
            Err(_) => std::ptr::null_mut(),
        }
    })
}

/// Update an existing note by ID. Returns updated note JSON or null on error.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_update_note(
    id_str: *const c_char,
    title: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    let id_str = match unsafe { CStr::from_ptr(id_str) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let id: Uuid = match id_str.parse() {
        Ok(id) => id,
        Err(_) => return std::ptr::null_mut(),
    };
    let title = match unsafe { CStr::from_ptr(title) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let content = match unsafe { CStr::from_ptr(content) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return std::ptr::null_mut(),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return std::ptr::null_mut(),
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mut mgr) => match mgr.update(id, title, content).await {
                Ok(note) => {
                    let json = serde_json::to_string(&note).unwrap_or_default();
                    match CString::new(json) {
                        Ok(cs) => cs.into_raw(),
                        Err(_) => std::ptr::null_mut(),
                    }
                }
                Err(_) => std::ptr::null_mut(),
            },
            Err(_) => std::ptr::null_mut(),
        }
    })
}

/// Delete a note by ID. Returns 0 on success, -1 on error.
#[unsafe(no_mangle)]
pub extern "C" fn vn_delete_note(id_str: *const c_char) -> i32 {
    let id_str = match unsafe { CStr::from_ptr(id_str) }.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    let id: Uuid = match id_str.parse() {
        Ok(id) => id,
        Err(_) => return -1,
    };

    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return -1,
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return -1,
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mut mgr) => mgr.delete(id).await.map(|_| 0).unwrap_or(-1),
            Err(_) => -1,
        }
    })
}

/// Search notes by query string. Returns JSON array or null.
/// Pass empty string to list all notes.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_search_notes(query: *const c_char) -> *mut c_char {
    let query = match unsafe { CStr::from_ptr(query) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return std::ptr::null_mut(),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return std::ptr::null_mut(),
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mgr) => {
                let results = mgr.search(query);
                let json = serde_json::to_string(&results).unwrap_or_default();
                match CString::new(json) {
                    Ok(cs) => cs.into_raw(),
                    Err(_) => std::ptr::null_mut(),
                }
            }
            Err(_) => std::ptr::null_mut(),
        }
    })
}

/// Get a single note by UUID. Returns note JSON or null.
/// Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_get_note(id_str: *const c_char) -> *mut c_char {
    let id_str = match unsafe { CStr::from_ptr(id_str) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let id: Uuid = match id_str.parse() {
        Ok(id) => id,
        Err(_) => return std::ptr::null_mut(),
    };

    let dir = NOTES_DIR.lock().unwrap();
    let dir = match dir.as_ref() {
        Some(d) => d.clone(),
        None => return std::ptr::null_mut(),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return std::ptr::null_mut(),
    };
    rt.block_on(async {
        match voice_note_storage::manager::NoteManager::new(dir.into()).await {
            Ok(mgr) => match mgr.get_by_id(id) {
                Some(note) => {
                    let json = serde_json::to_string(&note).unwrap_or_default();
                    match CString::new(json) {
                        Ok(cs) => cs.into_raw(),
                        Err(_) => std::ptr::null_mut(),
                    }
                }
                None => std::ptr::null_mut(),
            },
            Err(_) => std::ptr::null_mut(),
        }
    })
}

// ---------------------------------------------------------------------------
// Version
// ---------------------------------------------------------------------------

/// Return library version string. Caller must free with vn_free_string().
#[unsafe(no_mangle)]
pub extern "C" fn vn_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}
