//! Wave A desktop UI shell state (FEAT-076).
//!
//! All seal/open and identity crypto stay in Rust. The Tauri/HTML layer is a
//! thin view over [`Shell`] — never reimplements cryptography in JS.
//!
//! Message seal uses Double Ratchet ([`sovereign_crypto::Session`]) after
//! [`Shell::ensure_local_session`] / [`Shell::establish_session`]. Production
//! peers must supply an X3DH-derived root (soft gap: live prekey fetch).

use super::DesktopError;
use rand::rngs::OsRng;
use rand::RngCore;
use sovereign_crypto::{RatchetMessage, Session};
use std::collections::{HashMap, HashSet};
use zeroize::Zeroize;

/// Which primary surface the thin UI should show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Conversation list (FEAT-070).
    List,
    /// Open thread + composer.
    Thread,
    /// Node URL settings (FEAT-077).
    Settings,
    /// Invite / add contact (FEAT-071).
    Invite,
}

/// Conversation row for desktop list (mirrors FEAT-070).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationRow {
    /// Local conversation id.
    pub id: String,
    /// Local display title.
    pub title: String,
    /// Peer `Sov_` or group id.
    pub peer_or_group_id: String,
    /// Unread count (local; no read receipts).
    pub unread: u32,
}

/// Delivery tick (FEAT-073) — not a read receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryStatus {
    /// Queued while offline.
    Pending,
    /// Accepted by node.
    Sent,
    /// Swarm ACK / delivered signal.
    Delivered,
    /// Permanent or retryable failure.
    Failed,
}

/// One thread message (plaintext is device-local only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadMessage {
    /// Message id.
    pub id: String,
    /// Opaque ciphertext (fixture or FFI envelope).
    pub ciphertext: Vec<u8>,
    /// Local plaintext after open; never logged.
    pub plaintext: Option<String>,
    /// Outbound vs inbound.
    pub outbound: bool,
    /// Delivery UX status.
    pub status: DeliveryStatus,
}

/// In-memory conversation index for CI / desktop smoke.
#[derive(Default)]
pub struct ConversationIndex {
    rows: Vec<ConversationRow>,
}

impl ConversationIndex {
    /// Upsert a conversation row.
    pub fn upsert(&mut self, row: ConversationRow) {
        if let Some(existing) = self.rows.iter_mut().find(|r| r.id == row.id) {
            *existing = row;
        } else {
            self.rows.push(row);
        }
    }

    /// List conversations sorted by title.
    pub fn list(&self) -> Vec<ConversationRow> {
        let mut v = self.rows.clone();
        v.sort_by(|a, b| a.title.cmp(&b.title));
        v
    }

    /// Lookup by id.
    pub fn get(&self, id: &str) -> Option<&ConversationRow> {
        self.rows.iter().find(|r| r.id == id)
    }
}

/// Node URL prefs (FEAT-077 parity on desktop).
///
/// # Errors
/// Returns [`DesktopError::Node`] for invalid or unacknowledged insecure HTTP.
pub fn parse_node_url(raw: &str, ack_insecure_http: bool) -> Result<String, DesktopError> {
    let s = raw.trim().trim_end_matches('/');
    let (scheme, rest) = s.split_once("://").ok_or(DesktopError::Node)?;
    let host = rest.split(['/', ':', '?']).next().unwrap_or("");
    if host.is_empty() {
        return Err(DesktopError::Node);
    }
    match scheme {
        "https" => Ok(s.to_string()),
        "http" => {
            let local = host == "127.0.0.1" || host == "localhost" || host == "::1";
            if local || ack_insecure_http {
                Ok(s.to_string())
            } else {
                Err(DesktopError::Node)
            }
        }
        _ => Err(DesktopError::Node),
    }
}

/// ADR-003: wake-only push/desktop notify — reject plaintext preview keys.
pub fn wake_only_payload_ok(keys: &[&str]) -> bool {
    const FORBIDDEN: &[&str] = &[
        "body",
        "message",
        "preview",
        "title",
        "sender",
        "sender_name",
        "subject",
        "plaintext",
    ];
    !keys
        .iter()
        .any(|k| FORBIDDEN.contains(&k.to_ascii_lowercase().as_str()))
}

/// Local OS notification body after decrypt (never from network payload).
pub fn local_notify_body() -> &'static str {
    "New message"
}

/// Seal as the complementary peer (responder) for loopback / unit tests.
///
/// # Errors
/// [`DesktopError::AeadFailed`] on crypto failure.
///
/// # Security
/// Uses the same shared root as [`Shell::establish_session`]; never log plaintext.
pub fn seal_as_peer(shared: [u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, DesktopError> {
    let mut bob = Session::new_responder(shared).map_err(|_| DesktopError::AeadFailed)?;
    let msg = bob.seal(plaintext).map_err(|_| DesktopError::AeadFailed)?;
    Ok(msg.encode())
}

/// Desktop Wave A session driving the thin Tauri/HTML shell (FEAT-076).
///
/// # Example
/// ```
/// use sovereign_desktop::wave_a::{Shell, Screen};
/// let mut s = Shell::new("Sov_desk");
/// let cid = s.add_contact("Sov_bob").unwrap();
/// s.ensure_local_session(&cid).unwrap();
/// s.open_thread(&cid).unwrap();
/// assert_eq!(s.screen(), Screen::Thread);
/// s.send_text("hello").unwrap();
/// ```
///
/// # Errors
/// Typed [`DesktopError`] / shell errors — safe strings; never log plaintext.
///
/// # Security
/// Plaintext only in memory; notifications use [`local_notify_body`]; no JS crypto.
pub struct Shell {
    local_public_id: String,
    screen: Screen,
    index: ConversationIndex,
    threads: HashMap<String, Vec<ThreadMessage>>,
    active_thread: Option<String>,
    node_url: String,
    online: bool,
    muted: HashSet<String>,
    blocked: HashSet<String>,
    msg_seq: u64,
    /// Per-conversation Double Ratchet (initiator / local send+recv).
    sessions: HashMap<String, Session>,
    /// Shared roots for loopback peer seal in tests (zeroized on drop via Shell Drop).
    session_roots: HashMap<String, [u8; 32]>,
}

impl Drop for Shell {
    fn drop(&mut self) {
        for root in self.session_roots.values_mut() {
            root.zeroize();
        }
    }
}

impl Shell {
    /// Create an unlocked shell for `local_public_id` (identity unlock is FEAT-057).
    pub fn new(local_public_id: impl Into<String>) -> Self {
        Self {
            local_public_id: local_public_id.into(),
            screen: Screen::List,
            index: ConversationIndex::default(),
            threads: HashMap::new(),
            active_thread: None,
            node_url: super::chat_smoke::default_node_url(),
            online: true,
            muted: HashSet::new(),
            blocked: HashSet::new(),
            msg_seq: 0,
            sessions: HashMap::new(),
            session_roots: HashMap::new(),
        }
    }

    /// Active conversation id when on the thread screen.
    pub fn active_thread_id(&self) -> Option<&str> {
        self.active_thread.as_deref()
    }

    /// Install a Double Ratchet session from an X3DH (or smoke) shared secret.
    ///
    /// # Errors
    /// [`DesktopError::AeadFailed`] if session init fails.
    ///
    /// # Security
    /// `shared` is copied then should be zeroized by the caller; Shell zeroizes on drop.
    pub fn establish_session(
        &mut self,
        conversation_id: &str,
        mut shared: [u8; 32],
    ) -> Result<(), DesktopError> {
        let session =
            Session::new_initiator(shared).map_err(|_| DesktopError::AeadFailed)?;
        self.sessions
            .insert(conversation_id.to_string(), session);
        self.session_roots
            .insert(conversation_id.to_string(), shared);
        shared.zeroize();
        Ok(())
    }

    /// OsRng shared root + initiator session (local smoke until live X3DH).
    ///
    /// Residual soft gap: replace with prekey/X3DH-derived root for production peers.
    pub fn ensure_local_session(&mut self, conversation_id: &str) -> Result<(), DesktopError> {
        if self.sessions.contains_key(conversation_id) {
            return Ok(());
        }
        let mut shared = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut shared)
            .map_err(|_| DesktopError::Backend)?;
        self.establish_session(conversation_id, shared)
    }

    /// Shared root for [`seal_as_peer`] loopback tests (None if no session).
    pub fn session_root(&self, conversation_id: &str) -> Option<[u8; 32]> {
        self.session_roots.get(conversation_id).copied()
    }

    /// Current screen for the thin UI.
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// Local `Sov_` id.
    pub fn local_public_id(&self) -> &str {
        &self.local_public_id
    }

    /// Configured node base URL.
    pub fn node_url(&self) -> &str {
        &self.node_url
    }

    /// Conversation list.
    pub fn conversations(&self) -> Vec<ConversationRow> {
        self.index.list()
    }

    /// Active thread messages (opened).
    pub fn active_messages(&self) -> Vec<ThreadMessage> {
        let Some(id) = &self.active_thread else {
            return vec![];
        };
        self.threads.get(id).cloned().unwrap_or_default()
    }

    /// Navigate to settings.
    pub fn show_settings(&mut self) {
        self.screen = Screen::Settings;
    }

    /// Navigate to invite.
    pub fn show_invite(&mut self) {
        self.screen = Screen::Invite;
    }

    /// Back to list.
    pub fn show_list(&mut self) {
        self.screen = Screen::List;
        self.active_thread = None;
    }

    /// Save node URL after parse (+ optional insecure ack).
    pub fn set_node_url(&mut self, raw: &str, ack_insecure_http: bool) -> Result<(), DesktopError> {
        self.node_url = parse_node_url(raw, ack_insecure_http)?;
        Ok(())
    }

    /// Simulate connectivity for outbox tests.
    pub fn set_online(&mut self, online: bool) {
        self.online = online;
    }

    /// Add 1:1 contact by peer `Sov_` id (FEAT-071).
    pub fn add_contact(&mut self, peer_id: &str) -> Result<String, DesktopError> {
        if !peer_id.starts_with("Sov_") || peer_id.len() < 5 {
            return Err(DesktopError::Corrupt);
        }
        if peer_id == self.local_public_id {
            return Err(DesktopError::Corrupt);
        }
        if self.blocked.contains(peer_id) {
            return Err(DesktopError::Backend);
        }
        let id = format!("c-{peer_id}");
        self.index.upsert(ConversationRow {
            id: id.clone(),
            title: peer_id.to_string(),
            peer_or_group_id: peer_id.to_string(),
            unread: 0,
        });
        self.threads.entry(id.clone()).or_default();
        self.screen = Screen::List;
        Ok(id)
    }

    /// Open a thread by conversation id.
    pub fn open_thread(&mut self, conversation_id: &str) -> Result<(), DesktopError> {
        if self.index.get(conversation_id).is_none() {
            return Err(DesktopError::NotFound);
        }
        self.active_thread = Some(conversation_id.to_string());
        self.screen = Screen::Thread;
        if let Some(row) = self.index.rows.iter_mut().find(|r| r.id == conversation_id) {
            row.unread = 0;
        }
        Ok(())
    }

    /// Compose and seal a text message (Double Ratchet — no JS crypto).
    pub fn send_text(&mut self, plaintext: &str) -> Result<ThreadMessage, DesktopError> {
        let conv_id = self
            .active_thread
            .clone()
            .ok_or(DesktopError::NotFound)?;
        if plaintext.is_empty() {
            return Err(DesktopError::AeadFailed);
        }
        let session = self
            .sessions
            .get_mut(&conv_id)
            .ok_or(DesktopError::SessionMissing)?;
        let sealed = session
            .seal(plaintext.as_bytes())
            .map_err(|_| DesktopError::AeadFailed)?;
        let ciphertext = sealed.encode();
        self.msg_seq += 1;
        let id = format!("m-{}", self.msg_seq);
        let status = if self.online {
            DeliveryStatus::Sent
        } else {
            DeliveryStatus::Pending
        };
        let msg = ThreadMessage {
            id,
            ciphertext,
            plaintext: Some(plaintext.to_string()),
            outbound: true,
            status,
        };
        self.threads
            .entry(conv_id.clone())
            .or_default()
            .push(msg.clone());
        if let Some(row) = self.index.rows.iter_mut().find(|r| r.id == conv_id) {
            // Preview stays local; not exported to notifications.
            let _ = row;
        }
        Ok(msg)
    }

    /// Flush pending outbox when online (FEAT-073).
    pub fn flush_outbox(&mut self) -> usize {
        if !self.online {
            return 0;
        }
        let mut n = 0;
        for msgs in self.threads.values_mut() {
            for m in msgs.iter_mut() {
                if m.status == DeliveryStatus::Pending {
                    m.status = DeliveryStatus::Sent;
                    n += 1;
                }
            }
        }
        n
    }

    /// Mark delivered (ACK) — not a read receipt.
    pub fn mark_delivered(&mut self, message_id: &str) -> bool {
        for msgs in self.threads.values_mut() {
            if let Some(m) = msgs.iter_mut().find(|m| m.id == message_id) {
                m.status = DeliveryStatus::Delivered;
                return true;
            }
        }
        false
    }

    /// Mute conversation notifications (FEAT-075).
    pub fn mute(&mut self, conversation_id: &str) {
        self.muted.insert(conversation_id.to_string());
    }

    /// Unmute.
    pub fn unmute(&mut self, conversation_id: &str) {
        self.muted.remove(conversation_id);
    }

    /// Block peer (FEAT-075).
    pub fn block(&mut self, peer_id: &str) {
        self.blocked.insert(peer_id.to_string());
    }

    /// Whether a local notification should show (mute + ADR-003 body).
    pub fn notification_for(&self, conversation_id: &str) -> Option<(&'static str, &'static str)> {
        if self.muted.contains(conversation_id) {
            return None;
        }
        Some(("SovereignChat", local_notify_body()))
    }

    /// Open inbound ciphertext into the thread (fail closed; Double Ratchet).
    pub fn receive_ciphertext(
        &mut self,
        conversation_id: &str,
        ciphertext: &[u8],
    ) -> Result<ThreadMessage, DesktopError> {
        let wire = RatchetMessage::decode(ciphertext).map_err(|_| DesktopError::AeadFailed)?;
        let session = self
            .sessions
            .get_mut(conversation_id)
            .ok_or(DesktopError::SessionMissing)?;
        let plain = session.open(&wire).map_err(|_| DesktopError::AeadFailed)?;
        let text = String::from_utf8(plain).map_err(|_| DesktopError::AeadFailed)?;
        self.msg_seq += 1;
        let msg = ThreadMessage {
            id: format!("m-{}", self.msg_seq),
            ciphertext: ciphertext.to_vec(),
            plaintext: Some(text),
            outbound: false,
            status: DeliveryStatus::Delivered,
        };
        self.threads
            .entry(conversation_id.to_string())
            .or_default()
            .push(msg.clone());
        if self.active_thread.as_deref() != Some(conversation_id) {
            if let Some(row) = self.index.rows.iter_mut().find(|r| r.id == conversation_id) {
                row.unread = row.unread.saturating_add(1);
            }
        }
        Ok(msg)
    }

    /// HTML snapshot for thin UI / CI (no secrets; plaintext only in thread panel).
    ///
    /// Soft gap: when Tauri WebView is available, this markup is served as
    /// `index.html` content regions; headless CI asserts structure here.
    pub fn render_html_snapshot(&self) -> String {
        let mut html = String::from(
            r#"<!doctype html><html lang="en"><body data-feat="076">"#,
        );
        html.push_str(&format!(
            r#"<div id="shell" data-screen="{:?}" data-node-url="{}" data-local-id="{}">"#,
            self.screen,
            escape_attr(self.node_url()),
            escape_attr(&self.local_public_id)
        ));
        html.push_str(r#"<nav id="nav-wave-a">"#);
        html.push_str(r#"<button id="nav-list" type="button">Conversations</button>"#);
        html.push_str(r#"<button id="nav-invite" type="button">Invite</button>"#);
        html.push_str(r#"<button id="nav-settings" type="button">Node</button>"#);
        html.push_str("</nav>");

        // List
        html.push_str(r#"<section id="panel-list" data-testid="conversation-list">"#);
        if self.conversations().is_empty() {
            html.push_str(r#"<p id="conversation-empty">No conversations yet</p>"#);
        } else {
            html.push_str("<ul>");
            for c in self.conversations() {
                html.push_str(&format!(
                    r#"<li id="conversation-row-{}" data-unread="{}">{}</li>"#,
                    escape_attr(&c.id),
                    c.unread,
                    escape_text(&c.title)
                ));
            }
            html.push_str("</ul>");
        }
        html.push_str("</section>");

        // Thread
        html.push_str(r#"<section id="panel-thread" data-testid="thread-screen">"#);
        if let Some(tid) = &self.active_thread {
            html.push_str(&format!(
                r#"<h2 id="thread-title">{}</h2><div id="thread-messages">"#,
                escape_text(tid)
            ));
            for m in self.active_messages() {
                let body = m.plaintext.as_deref().unwrap_or("…");
                let tick = match m.status {
                    DeliveryStatus::Pending => "Pending",
                    DeliveryStatus::Sent => "Sent",
                    DeliveryStatus::Delivered => "Delivered",
                    DeliveryStatus::Failed => "Failed",
                };
                html.push_str(&format!(
                    r#"<div class="bubble" id="bubble-{}" data-outbound="{}"><span>{}</span>"#,
                    escape_attr(&m.id),
                    m.outbound,
                    escape_text(body)
                ));
                if m.outbound {
                    html.push_str(&format!(
                        r#"<span class="delivery-tick" data-testid="delivery-tick">{tick}</span>"#
                    ));
                }
                html.push_str("</div>");
            }
            html.push_str("</div>");
            html.push_str(
                r#"<form id="composer"><input id="composer-field" type="text"/><button id="composer-send" type="submit">Send</button></form>"#,
            );
        }
        html.push_str("</section>");

        // Settings
        html.push_str(r#"<section id="panel-settings" data-testid="node-settings">"#);
        html.push_str(&format!(
            r#"<input id="node-url-field" value="{}"/><button id="node-save" type="button">Validate &amp; save</button>"#,
            escape_attr(self.node_url())
        ));
        html.push_str("</section>");

        // Invite
        html.push_str(r#"<section id="panel-invite" data-testid="invite-share">"#);
        html.push_str(&format!(
            r#"<p id="invite-local-id">{}</p><input id="add-contact-field"/><button id="add-contact-confirm" type="button">Start chat</button>"#,
            escape_text(&self.local_public_id)
        ));
        html.push_str("</section>");

        html.push_str("</div></body></html>");
        html
    }
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
