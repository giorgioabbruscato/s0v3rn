//! Tauri WebView host for SovereignChat desktop (FEAT-069).
//!
//! Cryptography and Wave A state live in [`sovereign_desktop`]; this crate only
//! exposes invoke commands and window bootstrap. CI without WebKit continues to
//! use `cargo test -p sovereign-desktop` + `sovereign-desktop-smoke`.

#![deny(missing_docs)]

mod commands;
mod state;

pub use state::{snapshot, AppState, CmdError, ShellSnapshot};

/// Build the Tauri application (used by `main` and mobile targets).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::identity_create,
            commands::identity_restore,
            commands::shell_snapshot,
            commands::add_contact,
            commands::open_thread,
            commands::send_text,
            commands::set_node_url,
            commands::navigate,
            commands::node_health,
            commands::chat_smoke_roundtrip,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SovereignChat desktop");
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_desktop::wave_a::Shell;
    use sovereign_desktop::DesktopError;

    #[test]
    fn snapshot_lists_conversations() {
        let mut shell = Shell::new("Sov_desk");
        let cid = shell.add_contact("Sov_bob").unwrap();
        shell.ensure_local_session(&cid).unwrap();
        shell.open_thread(&cid).unwrap();
        shell.send_text("hi").unwrap();
        let snap = snapshot(&shell);
        assert_eq!(snap.public_id, "Sov_desk");
        assert_eq!(snap.conversations.len(), 1);
        assert_eq!(snap.messages.len(), 1);
        assert_eq!(snap.messages[0].text, "hi");
        assert_eq!(snap.screen, "thread");
    }

    #[test]
    fn cmd_error_from_desktop_is_safe() {
        let e = CmdError::from(DesktopError::AeadFailed);
        assert_eq!(e.code, "AEAD_FAILED");
        assert!(!e.message.to_lowercase().contains("pin"));
    }
}
