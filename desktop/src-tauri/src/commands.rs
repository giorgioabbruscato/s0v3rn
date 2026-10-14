//! Tauri invoke commands (FEAT-069) — thin wrappers over `sovereign_desktop`.

use sovereign_desktop::wave_a::Shell;
use sovereign_desktop::{create_and_persist, restore};
use tauri::State;

use crate::state::{snapshot, AppState, CmdError, ShellSnapshot};

/// Create identity, persist (memory in default host smoke), unlock shell.
#[tauri::command]
pub fn identity_create(pin: String, state: State<'_, AppState>) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let (pid, _) = create_and_persist(&g.store, &pin)?;
    let shell = Shell::new(&pid);
    g.public_id = Some(pid);
    g.shell = Some(shell);
    Ok(snapshot(g.shell.as_ref().unwrap()))
}

/// Restore identity from store + unlock shell.
#[tauri::command]
pub fn identity_restore(
    public_id: String,
    pin: String,
    state: State<'_, AppState>,
) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let pid = restore(&g.store, &public_id, &pin)?;
    g.public_id = Some(pid.clone());
    g.shell = Some(Shell::new(pid));
    Ok(snapshot(g.shell.as_ref().unwrap()))
}

/// Return current shell snapshot (or error if locked).
#[tauri::command]
pub fn shell_snapshot(state: State<'_, AppState>) -> Result<ShellSnapshot, CmdError> {
    let g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_ref().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    Ok(snapshot(shell))
}

/// Add contact by `Sov_` id and establish a local Double Ratchet session.
#[tauri::command]
pub fn add_contact(peer_id: String, state: State<'_, AppState>) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_mut().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    let cid = shell.add_contact(&peer_id)?;
    shell.ensure_local_session(&cid)?;
    Ok(snapshot(shell))
}

/// Open a conversation thread.
#[tauri::command]
pub fn open_thread(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_mut().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    shell.open_thread(&conversation_id)?;
    Ok(snapshot(shell))
}

/// Send text via Rust Double Ratchet seal (no JS crypto).
#[tauri::command]
pub fn send_text(plaintext: String, state: State<'_, AppState>) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_mut().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    shell.send_text(&plaintext)?;
    Ok(snapshot(shell))
}

/// Validate + save node URL.
#[tauri::command]
pub fn set_node_url(
    url: String,
    ack_insecure_http: bool,
    state: State<'_, AppState>,
) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_mut().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    shell.set_node_url(&url, ack_insecure_http)?;
    Ok(snapshot(shell))
}

/// Navigate to settings / invite / list.
#[tauri::command]
pub fn navigate(screen: String, state: State<'_, AppState>) -> Result<ShellSnapshot, CmdError> {
    let mut g = state.inner.lock().map_err(|_| CmdError {
        code: "BACKEND".into(),
        message: "Keystore unavailable".into(),
    })?;
    let shell = g.shell.as_mut().ok_or(CmdError {
        code: "NOT_FOUND".into(),
        message: "No saved identity".into(),
    })?;
    match screen.as_str() {
        "list" => shell.show_list(),
        "settings" => shell.show_settings(),
        "invite" => shell.show_invite(),
        _ => {
            return Err(CmdError {
                code: "CORRUPT".into(),
                message: "Unknown screen".into(),
            })
        }
    }
    Ok(snapshot(shell))
}

/// Health-check configured node (async).
#[tauri::command]
pub async fn node_health(state: State<'_, AppState>) -> Result<bool, CmdError> {
    let url = {
        let g = state.inner.lock().map_err(|_| CmdError {
            code: "BACKEND".into(),
            message: "Keystore unavailable".into(),
        })?;
        let shell = g.shell.as_ref().ok_or(CmdError {
            code: "NOT_FOUND".into(),
            message: "No saved identity".into(),
        })?;
        shell.node_url().to_string()
    };
    sovereign_desktop::chat_smoke::health(&url)
        .await
        .map_err(CmdError::from)
}

/// Ciphertext round-trip smoke against local node (opaque bytes only).
#[tauri::command]
pub async fn chat_smoke_roundtrip(
    ciphertext_hex: String,
    state: State<'_, AppState>,
) -> Result<bool, CmdError> {
    let url = {
        let g = state.inner.lock().map_err(|_| CmdError {
            code: "BACKEND".into(),
            message: "Keystore unavailable".into(),
        })?;
        let shell = g.shell.as_ref().ok_or(CmdError {
            code: "NOT_FOUND".into(),
            message: "No saved identity".into(),
        })?;
        shell.node_url().to_string()
    };
    let bytes = hex::decode(ciphertext_hex).map_err(|_| CmdError {
        code: "CORRUPT".into(),
        message: "Corrupt identity".into(),
    })?;
    sovereign_desktop::chat_smoke::ciphertext_roundtrip(&url, &bytes)
        .await
        .map_err(CmdError::from)
}
