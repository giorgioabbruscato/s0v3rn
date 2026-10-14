//! Shared Tauri app state and DTOs (FEAT-069).

use std::sync::Mutex;

use serde::Serialize;
use sovereign_desktop::wave_a::{self, Shell};
use sovereign_desktop::{memory_store, DesktopError, MemoryIdentityStore};

/// Process-local app state (identity unlock + Wave A shell).
pub struct AppState {
    /// Interior mutable shell + store.
    pub inner: Mutex<AppInner>,
}

/// Locked state contents.
pub struct AppInner {
    /// Unlocked public id.
    pub public_id: Option<String>,
    /// Wave A shell.
    pub shell: Option<Shell>,
    /// Memory store for unattended smoke; production uses OS keychain separately.
    pub store: MemoryIdentityStore,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(AppInner {
                public_id: None,
                shell: None,
                store: memory_store(),
            }),
        }
    }
}

/// Safe error string for the WebView (never PIN / keys / plaintext).
#[derive(Debug, Serialize)]
pub struct CmdError {
    /// Stable code.
    pub code: String,
    /// User-safe message.
    pub message: String,
}

impl From<DesktopError> for CmdError {
    fn from(e: DesktopError) -> Self {
        let (code, message) = match e {
            DesktopError::Backend => ("BACKEND", "Keystore unavailable"),
            DesktopError::NotFound => ("NOT_FOUND", "No saved identity"),
            DesktopError::AeadFailed => ("AEAD_FAILED", "Unlock failed"),
            DesktopError::Node => ("NODE", "Node unreachable or invalid URL"),
            DesktopError::Corrupt => ("CORRUPT", "Corrupt identity"),
            DesktopError::SessionMissing => ("SESSION_MISSING", "Session missing — resync required"),
        };
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Snapshot returned to the thin HTML UI.
#[derive(Debug, Serialize)]
pub struct ShellSnapshot {
    /// Local `Sov_` id.
    pub public_id: String,
    /// Current screen name.
    pub screen: String,
    /// Node base URL.
    pub node_url: String,
    /// Conversation rows.
    pub conversations: Vec<ConvDto>,
    /// Active thread messages (if any).
    pub messages: Vec<MsgDto>,
    /// Active conversation id.
    pub active_thread: Option<String>,
}

/// Conversation list row DTO.
#[derive(Debug, Serialize)]
pub struct ConvDto {
    /// Conversation id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Unread count.
    pub unread: u32,
}

/// Thread message DTO.
#[derive(Debug, Serialize)]
pub struct MsgDto {
    /// Message id.
    pub id: String,
    /// Local plaintext (device only).
    pub text: String,
    /// Outbound?
    pub outbound: bool,
    /// Delivery tick label.
    pub status: String,
}

/// Build a UI snapshot from [`Shell`].
pub fn snapshot(shell: &Shell) -> ShellSnapshot {
    let screen = match shell.screen() {
        wave_a::Screen::List => "list",
        wave_a::Screen::Thread => "thread",
        wave_a::Screen::Settings => "settings",
        wave_a::Screen::Invite => "invite",
    };
    let messages = shell
        .active_messages()
        .into_iter()
        .map(|m| MsgDto {
            id: m.id,
            text: m.plaintext.unwrap_or_default(),
            outbound: m.outbound,
            status: match m.status {
                wave_a::DeliveryStatus::Pending => "Pending",
                wave_a::DeliveryStatus::Sent => "Sent",
                wave_a::DeliveryStatus::Delivered => "Delivered",
                wave_a::DeliveryStatus::Failed => "Failed",
            }
            .into(),
        })
        .collect();
    let conversations = shell
        .conversations()
        .into_iter()
        .map(|c| ConvDto {
            id: c.id,
            title: c.title,
            unread: c.unread,
        })
        .collect();
    ShellSnapshot {
        public_id: shell.local_public_id().to_string(),
        screen: screen.into(),
        node_url: shell.node_url().to_string(),
        conversations,
        messages,
        active_thread: shell.active_thread_id().map(str::to_string),
    }
}
