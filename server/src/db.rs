//! SQLCipher-encrypted SQLite persistence (FEAT-047 / ADR-002).
//!
//! The DB file is encrypted at rest via SQLCipher `PRAGMA key`. Column-level
//! AEAD remains as optional defense in depth for selected blobs.
//!
//! # Examples
//!
//! ```ignore
//! let key = config.db_key();
//! let db = Db::open(Path::new("./data"), key)?;
//! ```
//!
//! # Errors
//!
//! - [`DbError::WrongKey`] — encrypted file opened with incorrect key (no key material logged)
//! - [`DbError::Sqlite`] — other SQLite/SQLCipher failures
//!
//! # Security
//!
//! Never log `key` or sealed plaintext. Production has no plaintext-file fallback
//! on [`Db::open`]; use [`Db::migrate_from_plaintext`] for one-way soft-gap upgrades.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::ErrorCode;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Signed Pre-Key / prekey bundle retention (Phase-4: 7 days; PRIV-008 / TASK-109).
pub const PREKEY_RETENTION_SECS: i64 = 7 * 24 * 60 * 60;
/// Used OPK replay markers kept for the same window as SPK rotation.
pub const USED_OPK_RETENTION_SECS: i64 = PREKEY_RETENTION_SECS;
/// Stale swarm assignments without refresh/rotate (TASK-109).
pub const SWARM_RETENTION_SECS: i64 = 7 * 24 * 60 * 60;
/// Vacuum rate-limit buckets whose window started older than this.
pub const RATE_LIMIT_RETENTION_SECS: i64 = 24 * 60 * 60;

/// Shared DB handle.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
    key: [u8; 32],
}

/// Row counts removed by [`Db::erase_subject`] (TASK-105).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EraseCounts {
    /// Messages with matching `owner_id`.
    pub messages: u64,
    /// Prekey bundle rows.
    pub prekeys: u64,
    /// Used OPK marker rows.
    pub used_opks: u64,
    /// Swarm assignment rows.
    pub swarm: u64,
}

/// Swarm slice in a subject export.
#[derive(Debug, Clone)]
pub struct SwarmExport {
    /// Nodes JSON as stored.
    pub nodes_json: String,
    /// Assignment epoch.
    pub epoch: u64,
}

/// One message row in a subject export (ciphertext opaque to the node).
#[derive(Debug, Clone)]
pub struct MessageExport {
    /// Message id.
    pub message_id: String,
    /// Swarm id.
    pub swarm_id: String,
    /// Ciphertext hex.
    pub ciphertext_hex: String,
    /// Expiry unix seconds.
    pub expires_at: i64,
}

/// Node-held export for a `Sov_…` subject (not a full Art. 20 package).
#[derive(Debug, Clone)]
pub struct SubjectExport {
    /// Subject public id.
    pub sovereign_id: String,
    /// Sealed prekey bundle JSON as hex, if present.
    pub prekeys_bundle_hex: Option<String>,
    /// Swarm assignment, if present.
    pub swarm: Option<SwarmExport>,
    /// Undelivered non-expired messages owned by the subject.
    pub messages: Vec<MessageExport>,
    /// Consumed OPK ids recorded for the subject.
    pub used_opk_ids: Vec<u32>,
}

/// DB errors.
#[derive(Debug, Error)]
pub enum DbError {
    /// SQLite / SQLCipher.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Wrong encryption key for an existing encrypted database.
    #[error("wrong database key")]
    WrongKey,
    /// Crypto (column AEAD).
    #[error("db crypto")]
    Crypto,
    /// Lock.
    #[error("db lock poisoned")]
    Lock,
    /// Not found.
    #[error("not found")]
    NotFound,
    /// Guardian token mismatch (recovery vault).
    #[error("unauthorized")]
    Unauthorized,
    /// Unique constraint / duplicate resource.
    #[error("conflict")]
    Conflict,
    /// Bad input / IO.
    #[error("invalid parameter")]
    Invalid,
    /// Migration failure.
    #[error("migration failed")]
    Migrate,
}

/// SHA-256 digest of a guardian token (never store plaintext).
///
/// # Security
///
/// Persist only this digest. Never log `token` or write it to SQL as plaintext.
pub fn hash_guardian_token(token: &str) -> [u8; 32] {
    let dig = Sha256::digest(token.as_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&dig);
    out
}

/// Constant-time equality for 32-byte digests (TASK-079).
///
/// # Security
///
/// Avoids early-exit compares on guardian hashes.
pub fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

impl Db {
    /// Open (or create) an **encrypted** database at `data_dir/node.db` and migrate schema.
    ///
    /// Applies SQLCipher key before any schema access. Wrong key → [`DbError::WrongKey`].
    /// Does not silently open a plaintext soft-gap file; use [`Self::migrate_from_plaintext`].
    pub fn open(data_dir: &Path, key: [u8; 32]) -> Result<Self, DbError> {
        std::fs::create_dir_all(data_dir).map_err(|_| DbError::Invalid)?;
        let path = data_dir.join("node.db");
        let conn = Connection::open(&path)?;
        apply_sqlcipher_key(&conn, &key)?;
        verify_key(&conn)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
            key,
        };
        db.migrate()?;
        Ok(db)
    }

    /// In-memory encrypted DB for tests.
    pub fn open_memory(key: [u8; 32]) -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        apply_sqlcipher_key(&conn, &key)?;
        verify_key(&conn)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
            key,
        };
        db.migrate()?;
        Ok(db)
    }

    /// One-way migration from a Sprint 6 plaintext (AEAD-column soft-gap) SQLite file
    /// into a new SQLCipher-encrypted `data_dir/node.db`.
    ///
    /// Copies known tables; leaves `plaintext_path` untouched. Sealed column bytes are
    /// preserved (defense in depth). Destination must not already exist.
    pub fn migrate_from_plaintext(
        plaintext_path: &Path,
        data_dir: &Path,
        key: [u8; 32],
    ) -> Result<Self, DbError> {
        if !plaintext_path.is_file() {
            return Err(DbError::Invalid);
        }
        std::fs::create_dir_all(data_dir).map_err(|_| DbError::Invalid)?;
        let dest = data_dir.join("node.db");
        if dest.exists() {
            return Err(DbError::Migrate);
        }

        let plain = Connection::open(plaintext_path)?;
        // Soft-gap files are unencrypted — do not set PRAGMA key.
        plain
            .query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0))
            .map_err(|_| DbError::Migrate)?;

        let enc = Self::open(data_dir, key)?;
        copy_softgap_tables(&plain, &enc)?;
        Ok(enc)
    }

    /// Path helper for operators / docs.
    pub fn default_db_path(data_dir: &Path) -> PathBuf {
        data_dir.join("node.db")
    }

    fn migrate(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS schema_migrations (
              version INTEGER PRIMARY KEY
            );
            CREATE TABLE IF NOT EXISTS messages (
              message_id TEXT PRIMARY KEY,
              swarm_id TEXT NOT NULL,
              ciphertext BLOB NOT NULL,
              expires_at INTEGER NOT NULL,
              delivered INTEGER NOT NULL DEFAULT 0,
              owner_id TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS prekeys (
              sovereign_id TEXT PRIMARY KEY,
              bundle_sealed BLOB NOT NULL,
              updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS used_opks (
              sovereign_id TEXT NOT NULL,
              opk_id INTEGER NOT NULL,
              used_at INTEGER NOT NULL DEFAULT 0,
              PRIMARY KEY (sovereign_id, opk_id)
            );
            CREATE TABLE IF NOT EXISTS swarm_assign (
              sovereign_id TEXT PRIMARY KEY,
              nodes_json TEXT NOT NULL,
              epoch INTEGER NOT NULL,
              updated_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS node_status (
              node_id TEXT PRIMARY KEY,
              reputation REAL NOT NULL,
              available INTEGER NOT NULL,
              updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS recovery_vaults (
              vault_id TEXT PRIMARY KEY,
              fragment_sealed BLOB NOT NULL,
              expires_at INTEGER NOT NULL,
              retrieved INTEGER NOT NULL DEFAULT 0,
              guardian_hash BLOB NOT NULL
            );
            CREATE TABLE IF NOT EXISTS rate_limits (
              bucket TEXT PRIMARY KEY,
              count INTEGER NOT NULL,
              window_start INTEGER NOT NULL
            );
            "#,
        )?;
        let ver: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version),0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if ver < 1 {
            conn.execute("INSERT INTO schema_migrations(version) VALUES (1)", [])?;
        }
        // v2 marks SQLCipher-at-rest as the production default (ADR-002).
        if ver < 2 {
            conn.execute("INSERT INTO schema_migrations(version) VALUES (2)", [])?;
        }
        // v3: guardian_hash on recovery vaults (TASK-079 / SC-CRIT-003).
        if ver < 3 {
            let mut has_guardian = false;
            let mut stmt = conn.prepare("PRAGMA table_info(recovery_vaults)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for row in rows {
                if row? == "guardian_hash" {
                    has_guardian = true;
                    break;
                }
            }
            if !has_guardian {
                // Drop unverifiable vaults; empty DEFAULT hash is not a valid verifier.
                conn.execute("DELETE FROM recovery_vaults", [])?;
                conn.execute(
                    "ALTER TABLE recovery_vaults ADD COLUMN guardian_hash BLOB NOT NULL DEFAULT X''",
                    [],
                )?;
            }
            conn.execute("INSERT INTO schema_migrations(version) VALUES (3)", [])?;
        }
        // v4: owner_id on messages for BOLA (TASK-080 / SC-CRIT-001).
        if ver < 4 {
            let mut has_owner = false;
            let mut stmt = conn.prepare("PRAGMA table_info(messages)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for row in rows {
                if row? == "owner_id" {
                    has_owner = true;
                    break;
                }
            }
            if !has_owner {
                conn.execute(
                    "ALTER TABLE messages ADD COLUMN owner_id TEXT NOT NULL DEFAULT ''",
                    [],
                )?;
            }
            conn.execute("INSERT INTO schema_migrations(version) VALUES (4)", [])?;
        }
        // v5: retention timestamps for prekey/OPK/swarm/rate_limit GC (TASK-109 / PRIV-008).
        if ver < 5 {
            let now = Self::now();
            if !Self::table_has_column(&conn, "used_opks", "used_at")? {
                conn.execute(
                    "ALTER TABLE used_opks ADD COLUMN used_at INTEGER NOT NULL DEFAULT 0",
                    [],
                )?;
            }
            if !Self::table_has_column(&conn, "swarm_assign", "updated_at")? {
                conn.execute(
                    "ALTER TABLE swarm_assign ADD COLUMN updated_at INTEGER NOT NULL DEFAULT 0",
                    [],
                )?;
            }
            // Treat legacy rows as freshly written so GC does not wipe active replay/swarm state.
            conn.execute(
                "UPDATE used_opks SET used_at=?1 WHERE used_at=0",
                params![now],
            )?;
            conn.execute(
                "UPDATE swarm_assign SET updated_at=?1 WHERE updated_at=0",
                params![now],
            )?;
            conn.execute("INSERT INTO schema_migrations(version) VALUES (5)", [])?;
        }
        Ok(())
    }

    fn table_has_column(conn: &Connection, table: &str, column: &str) -> Result<bool, DbError> {
        let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
        for row in rows {
            if row? == column {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    }

    fn seal(&self, plaintext: &[u8]) -> Result<Vec<u8>, DbError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|_| DbError::Crypto)?;
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        let ct = cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .map_err(|_| DbError::Crypto)?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&ct);
        Ok(out)
    }

    fn open_sealed(&self, sealed: &[u8]) -> Result<Vec<u8>, DbError> {
        if sealed.len() < 12 + 16 {
            return Err(DbError::Crypto);
        }
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|_| DbError::Crypto)?;
        cipher
            .decrypt(Nonce::from_slice(&sealed[..12]), &sealed[12..])
            .map_err(|_| DbError::Crypto)
    }

    /// Store encrypted message blob with optional owner binding (TASK-080).
    ///
    /// `owner_id` is the storer's `Sov_…` public id (empty only for lab unscoped rows).
    pub fn store_message(
        &self,
        message_id: &str,
        swarm_id: &str,
        ciphertext: &[u8],
        ttl_secs: i64,
        owner_id: &str,
    ) -> Result<(), DbError> {
        if message_id.is_empty() || swarm_id.is_empty() || ciphertext.is_empty() {
            return Err(DbError::Invalid);
        }
        let expires = Self::now() + ttl_secs;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO messages(message_id, swarm_id, ciphertext, expires_at, delivered, owner_id)
             VALUES (?1,?2,?3,?4,0,?5)",
            params![message_id, swarm_id, ciphertext, expires, owner_id],
        )?;
        Ok(())
    }

    /// Retrieve undelivered non-expired messages for swarm owned by `owner_id`.
    pub fn get_messages_for_owner(
        &self,
        swarm_id: &str,
        owner_id: &str,
        limit: i64,
    ) -> Result<Vec<(String, Vec<u8>)>, DbError> {
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT message_id, ciphertext FROM messages
             WHERE swarm_id=?1 AND owner_id=?2 AND delivered=0 AND expires_at>?3
             ORDER BY expires_at ASC LIMIT ?4",
        )?;
        let rows = stmt
            .query_map(params![swarm_id, owner_id, now, limit], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Lab-only unscoped retrieve (empty `owner_id` rows + all owners). Prefer
    /// [`Self::get_messages_for_owner`] when capability auth is required.
    pub fn get_messages(&self, swarm_id: &str, limit: i64) -> Result<Vec<(String, Vec<u8>)>, DbError> {
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT message_id, ciphertext FROM messages
             WHERE swarm_id=?1 AND delivered=0 AND expires_at>?2
             ORDER BY expires_at ASC LIMIT ?3",
        )?;
        let rows = stmt
            .query_map(params![swarm_id, now, limit], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Return `(swarm_id, owner_id)` for a message.
    pub fn message_meta(&self, message_id: &str) -> Result<(String, String), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.query_row(
            "SELECT swarm_id, owner_id FROM messages WHERE message_id=?1",
            params![message_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| DbError::NotFound)
    }

    /// Delete message immediately.
    pub fn delete_message(&self, message_id: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let n = conn.execute(
            "DELETE FROM messages WHERE message_id=?1",
            params![message_id],
        )?;
        if n == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    /// Mark delivered.
    pub fn ack_message(&self, message_id: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "UPDATE messages SET delivered=1 WHERE message_id=?1",
            params![message_id],
        )?;
        Ok(())
    }

    /// Purge expired TTL rows and retention-aged metadata (TASK-109 / PRIV-008).
    ///
    /// Removes: expired messages/vaults; prekey bundles older than
    /// [`PREKEY_RETENTION_SECS`]; used OPK markers older than
    /// [`USED_OPK_RETENTION_SECS`]; stale swarm assignments; aged rate_limit buckets.
    ///
    /// Fresh SPK/OPK/swarm rows are retained so online X3DH continues within the window.
    pub fn cleanup_expired(&self) -> Result<u64, DbError> {
        self.cleanup_expired_at(Self::now())
    }

    fn cleanup_expired_at(&self, now: i64) -> Result<u64, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let a = conn.execute("DELETE FROM messages WHERE expires_at<=?1", params![now])? as u64;
        let b = conn.execute(
            "DELETE FROM recovery_vaults WHERE expires_at<=?1 OR retrieved=1",
            params![now],
        )? as u64;
        let prekey_cut = now.saturating_sub(PREKEY_RETENTION_SECS);
        let c = conn.execute(
            "DELETE FROM prekeys WHERE updated_at<=?1",
            params![prekey_cut],
        )? as u64;
        let opk_cut = now.saturating_sub(USED_OPK_RETENTION_SECS);
        let d = conn.execute(
            "DELETE FROM used_opks WHERE used_at<=?1",
            params![opk_cut],
        )? as u64;
        let swarm_cut = now.saturating_sub(SWARM_RETENTION_SECS);
        let e = conn.execute(
            "DELETE FROM swarm_assign WHERE updated_at<=?1",
            params![swarm_cut],
        )? as u64;
        let rate_cut = now.saturating_sub(RATE_LIMIT_RETENTION_SECS);
        let f = conn.execute(
            "DELETE FROM rate_limits WHERE window_start<=?1",
            params![rate_cut],
        )? as u64;
        Ok(a + b + c + d + e + f)
    }

    /// Erase node-held rows for a subject (`Sov_…`) — DSAR Art. 17 engineering path (TASK-105).
    ///
    /// Removes messages owned by the subject, prekeys, used OPKs, and swarm assignment.
    /// Does not create a PII registry; callers may hash `sovereign_id` for receipts only.
    pub fn erase_subject(&self, sovereign_id: &str) -> Result<EraseCounts, DbError> {
        if sovereign_id.is_empty() {
            return Err(DbError::Invalid);
        }
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let messages = conn.execute(
            "DELETE FROM messages WHERE owner_id=?1",
            params![sovereign_id],
        )? as u64;
        let prekeys = conn.execute(
            "DELETE FROM prekeys WHERE sovereign_id=?1",
            params![sovereign_id],
        )? as u64;
        let used_opks = conn.execute(
            "DELETE FROM used_opks WHERE sovereign_id=?1",
            params![sovereign_id],
        )? as u64;
        let swarm = conn.execute(
            "DELETE FROM swarm_assign WHERE sovereign_id=?1",
            params![sovereign_id],
        )? as u64;
        Ok(EraseCounts {
            messages,
            prekeys,
            used_opks,
            swarm,
        })
    }

    /// Export node-held rows for a subject (opaque ciphertext / metadata only).
    ///
    /// Not a complete Art. 15/20 portability package — see DSAR runbook (client mnemonic).
    pub fn export_subject(&self, sovereign_id: &str) -> Result<SubjectExport, DbError> {
        if sovereign_id.is_empty() {
            return Err(DbError::Invalid);
        }
        let prekeys_hex = match self.get_prekeys(sovereign_id) {
            Ok(b) => Some(hex::encode(b)),
            Err(DbError::NotFound) => None,
            Err(e) => return Err(e),
        };
        let swarm = match self.get_swarm(sovereign_id) {
            Ok((nodes, epoch)) => Some(SwarmExport { nodes_json: nodes, epoch }),
            Err(DbError::NotFound) => None,
            Err(e) => return Err(e),
        };
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT message_id, swarm_id, ciphertext, expires_at FROM messages
             WHERE owner_id=?1 AND expires_at>?2",
        )?;
        let messages = stmt
            .query_map(params![sovereign_id, now], |r| {
                Ok(MessageExport {
                    message_id: r.get(0)?,
                    swarm_id: r.get(1)?,
                    ciphertext_hex: hex::encode(r.get::<_, Vec<u8>>(2)?),
                    expires_at: r.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut opk_stmt =
            conn.prepare("SELECT opk_id FROM used_opks WHERE sovereign_id=?1 ORDER BY opk_id")?;
        let used_opk_ids = opk_stmt
            .query_map(params![sovereign_id], |r| r.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|i| i as u32)
            .collect();
        Ok(SubjectExport {
            sovereign_id: sovereign_id.to_string(),
            prekeys_bundle_hex: prekeys_hex,
            swarm,
            messages,
            used_opk_ids,
        })
    }

    /// Upload sealed prekey bundle JSON.
    pub fn put_prekeys(&self, sovereign_id: &str, bundle_json: &[u8]) -> Result<(), DbError> {
        let sealed = self.seal(bundle_json)?;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO prekeys(sovereign_id, bundle_sealed, updated_at) VALUES (?1,?2,?3)",
            params![sovereign_id, sealed, Self::now()],
        )?;
        Ok(())
    }

    /// Download prekey bundle JSON.
    pub fn get_prekeys(&self, sovereign_id: &str) -> Result<Vec<u8>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let sealed: Vec<u8> = conn
            .query_row(
                "SELECT bundle_sealed FROM prekeys WHERE sovereign_id=?1",
                params![sovereign_id],
                |r| r.get(0),
            )
            .map_err(|_| DbError::NotFound)?;
        self.open_sealed(&sealed)
    }

    /// Record OPK consumption.
    pub fn consume_opk(&self, sovereign_id: &str, opk_id: u32) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let n = conn.execute(
            "INSERT OR IGNORE INTO used_opks(sovereign_id, opk_id, used_at) VALUES (?1,?2,?3)",
            params![sovereign_id, opk_id, Self::now()],
        )?;
        if n == 0 {
            return Err(DbError::Invalid); // already used
        }
        Ok(())
    }

    /// Store swarm assignment.
    pub fn put_swarm(&self, sovereign_id: &str, nodes_json: &str, epoch: u64) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO swarm_assign(sovereign_id, nodes_json, epoch, updated_at) VALUES (?1,?2,?3,?4)",
            params![sovereign_id, nodes_json, epoch as i64, Self::now()],
        )?;
        Ok(())
    }

    /// Load swarm assignment.
    pub fn get_swarm(&self, sovereign_id: &str) -> Result<(String, u64), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.query_row(
            "SELECT nodes_json, epoch FROM swarm_assign WHERE sovereign_id=?1",
            params![sovereign_id],
            |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)),
        )
        .map_err(|_| DbError::NotFound)
    }

    /// Upsert node status.
    pub fn put_node_status(&self, node_id: &str, reputation: f64, available: bool) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO node_status(node_id, reputation, available, updated_at)
             VALUES (?1,?2,?3,?4)",
            params![node_id, reputation, available as i64, Self::now()],
        )?;
        Ok(())
    }

    /// Create recovery vault fragment (24h TTL). Persists guardian token hash only.
    ///
    /// Duplicate `vault_id` → [`DbError::Conflict`] (no overwrite).
    pub fn create_vault(
        &self,
        vault_id: &str,
        fragment: &[u8],
        guardian_token: &str,
    ) -> Result<(), DbError> {
        if vault_id.is_empty() || guardian_token.is_empty() {
            return Err(DbError::Invalid);
        }
        let guardian_hash = hash_guardian_token(guardian_token);
        let sealed = self.seal(fragment)?;
        let expires = Self::now() + 24 * 60 * 60;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        match conn.execute(
            "INSERT INTO recovery_vaults(vault_id, fragment_sealed, expires_at, retrieved, guardian_hash)
             VALUES (?1,?2,?3,0,?4)",
            params![vault_id, sealed, expires, guardian_hash.as_slice()],
        ) {
            Ok(_) => Ok(()),
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == ErrorCode::ConstraintViolation =>
            {
                Err(DbError::Conflict)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Retrieve vault fragment once after timing-safe guardian check; then delete.
    pub fn take_vault(&self, vault_id: &str, guardian_token: &str) -> Result<Vec<u8>, DbError> {
        if guardian_token.is_empty() {
            return Err(DbError::Unauthorized);
        }
        let presented = hash_guardian_token(guardian_token);
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let (sealed, expires, retrieved, stored_hash): (Vec<u8>, i64, i64, Vec<u8>) = conn
            .query_row(
                "SELECT fragment_sealed, expires_at, retrieved, guardian_hash
                 FROM recovery_vaults WHERE vault_id=?1",
                params![vault_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|_| DbError::NotFound)?;
        if retrieved != 0 || expires <= now {
            let _ = conn.execute(
                "DELETE FROM recovery_vaults WHERE vault_id=?1",
                params![vault_id],
            );
            return Err(DbError::NotFound);
        }
        let stored: [u8; 32] = stored_hash
            .as_slice()
            .try_into()
            .map_err(|_| DbError::Unauthorized)?;
        if !ct_eq_32(&presented, &stored) {
            return Err(DbError::Unauthorized);
        }
        conn.execute(
            "UPDATE recovery_vaults SET retrieved=1 WHERE vault_id=?1",
            params![vault_id],
        )?;
        let pt = self.open_sealed(&sealed)?;
        let _ = conn.execute(
            "DELETE FROM recovery_vaults WHERE vault_id=?1",
            params![vault_id],
        );
        Ok(pt)
    }

    /// Simple fixed-window rate limit. Returns false if over limit.
    pub fn rate_allow(&self, bucket: &str, limit: i64, window_secs: i64) -> Result<bool, DbError> {
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let row: Result<(i64, i64), _> = conn.query_row(
            "SELECT count, window_start FROM rate_limits WHERE bucket=?1",
            params![bucket],
            |r| Ok((r.get(0)?, r.get(1)?)),
        );
        match row {
            Ok((count, start)) if now - start < window_secs => {
                if count >= limit {
                    return Ok(false);
                }
                conn.execute(
                    "UPDATE rate_limits SET count=count+1 WHERE bucket=?1",
                    params![bucket],
                )?;
                Ok(true)
            }
            _ => {
                conn.execute(
                    "INSERT OR REPLACE INTO rate_limits(bucket, count, window_start) VALUES (?1,1,?2)",
                    params![bucket, now],
                )?;
                Ok(true)
            }
        }
    }
}

/// Apply SQLCipher raw key (`x'<64 hex>'`). Never log `key`.
fn apply_sqlcipher_key(conn: &Connection, key: &[u8; 32]) -> Result<(), DbError> {
    let hexkey = hex::encode(key);
    conn.pragma_update(None, "key", &format!("x'{hexkey}'"))?;
    Ok(())
}

/// Touch `sqlite_master` to fail fast on wrong key.
fn verify_key(conn: &Connection) -> Result<(), DbError> {
    match conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)) {
        Ok(_) => Ok(()),
        Err(e) => {
            let msg = e.to_string().to_lowercase();
            if msg.contains("file is not a database")
                || msg.contains("encrypted")
                || msg.contains("not a db")
                || msg.contains("hmac")
                || msg.contains("code: 26")
            {
                Err(DbError::WrongKey)
            } else {
                Err(DbError::Sqlite(e))
            }
        }
    }
}

fn copy_softgap_tables(plain: &Connection, enc: &Db) -> Result<(), DbError> {
    let dest = enc.conn.lock().map_err(|_| DbError::Lock)?;

    // messages (legacy rows without owner_id keep empty owner — unretriable)
    {
        let mut has_owner = false;
        {
            let mut info = plain.prepare("PRAGMA table_info(messages)")?;
            let cols = info.query_map([], |r| r.get::<_, String>(1))?;
            for col in cols {
                if col? == "owner_id" {
                    has_owner = true;
                    break;
                }
            }
        }
        if has_owner {
            let mut stmt = plain.prepare(
                "SELECT message_id, swarm_id, ciphertext, expires_at, delivered, owner_id
                 FROM messages",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })?;
            for row in rows {
                let (id, swarm, ct, exp, del, owner) = row?;
                dest.execute(
                    "INSERT OR REPLACE INTO messages(
                       message_id, swarm_id, ciphertext, expires_at, delivered, owner_id)
                     VALUES (?1,?2,?3,?4,?5,?6)",
                    params![id, swarm, ct, exp, del, owner],
                )?;
            }
        } else {
            let mut stmt = plain.prepare(
                "SELECT message_id, swarm_id, ciphertext, expires_at, delivered FROM messages",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })?;
            for row in rows {
                let (id, swarm, ct, exp, del) = row?;
                dest.execute(
                    "INSERT OR REPLACE INTO messages(
                       message_id, swarm_id, ciphertext, expires_at, delivered, owner_id)
                     VALUES (?1,?2,?3,?4,?5,'')",
                    params![id, swarm, ct, exp, del],
                )?;
            }
        }
    }

    // prekeys (keep sealed blobs)
    {
        let mut stmt =
            plain.prepare("SELECT sovereign_id, bundle_sealed, updated_at FROM prekeys")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (id, sealed, updated) = row?;
            dest.execute(
                "INSERT OR REPLACE INTO prekeys(sovereign_id, bundle_sealed, updated_at) VALUES (?1,?2,?3)",
                params![id, sealed, updated],
            )?;
        }
    }

    // recovery_vaults (skip rows without guardian_hash — unverifiable)
    {
        let mut has_guardian = false;
        {
            let mut info = plain.prepare("PRAGMA table_info(recovery_vaults)")?;
            let cols = info.query_map([], |r| r.get::<_, String>(1))?;
            for col in cols {
                if col? == "guardian_hash" {
                    has_guardian = true;
                    break;
                }
            }
        }
        if has_guardian {
            let mut stmt = plain.prepare(
                "SELECT vault_id, fragment_sealed, expires_at, retrieved, guardian_hash
                 FROM recovery_vaults",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Vec<u8>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Vec<u8>>(4)?,
                ))
            })?;
            for row in rows {
                let (id, sealed, exp, ret, ghash) = row?;
                if ghash.len() != 32 {
                    continue;
                }
                dest.execute(
                    "INSERT OR REPLACE INTO recovery_vaults(
                       vault_id, fragment_sealed, expires_at, retrieved, guardian_hash)
                     VALUES (?1,?2,?3,?4,?5)",
                    params![id, sealed, exp, ret, ghash],
                )?;
            }
        }
    }

    // swarm_assign
    {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let mut stmt =
            plain.prepare("SELECT sovereign_id, nodes_json, epoch FROM swarm_assign")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (id, nodes, epoch) = row?;
            dest.execute(
                "INSERT OR REPLACE INTO swarm_assign(sovereign_id, nodes_json, epoch, updated_at)
                 VALUES (?1,?2,?3,?4)",
                params![id, nodes, epoch, now],
            )?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn message_prekey_vault_flow() {
        let key = [7u8; 32];
        let db = Db::open_memory(key).unwrap();
        db.store_message("m1", "swarm-a", b"cipher", 60, "Sov_owner")
            .unwrap();
        let got = db
            .get_messages_for_owner("swarm-a", "Sov_owner", 10)
            .unwrap();
        assert_eq!(got.len(), 1);
        assert!(db
            .get_messages_for_owner("swarm-a", "Sov_other", 10)
            .unwrap()
            .is_empty());
        assert_eq!(db.message_meta("m1").unwrap().1, "Sov_owner");
        db.ack_message("m1").unwrap();
        db.delete_message("m1").unwrap();
        assert!(db.delete_message("m1").is_err());
        db.put_prekeys("Sov_x", b"{\"ok\":true}").unwrap();
        assert_eq!(db.get_prekeys("Sov_x").unwrap(), b"{\"ok\":true}");
        db.consume_opk("Sov_x", 1).unwrap();
        assert!(db.consume_opk("Sov_x", 1).is_err());
        let tok = "guardian-token-16b";
        db.create_vault("v1", b"frag", tok).unwrap();
        assert!(matches!(
            db.create_vault("v1", b"other", tok),
            Err(DbError::Conflict)
        ));
        assert!(matches!(
            db.take_vault("v1", "wrong-token-xxxxx"),
            Err(DbError::Unauthorized)
        ));
        assert_eq!(db.take_vault("v1", tok).unwrap(), b"frag");
        assert!(db.take_vault("v1", tok).is_err());
        assert!(db.rate_allow("ip:1", 2, 60).unwrap());
        assert!(db.rate_allow("ip:1", 2, 60).unwrap());
        assert!(!db.rate_allow("ip:1", 2, 60).unwrap());
        let _ = db.cleanup_expired().unwrap();
    }

    #[test]
    fn retention_gc_removes_aged_prekey_swarm_opk_rate_rows() {
        let key = [9u8; 32];
        let db = Db::open_memory(key).unwrap();
        db.put_prekeys("Sov_old", b"{\"spk\":1}").unwrap();
        db.put_prekeys("Sov_fresh", b"{\"spk\":2}").unwrap();
        db.consume_opk("Sov_old", 7).unwrap();
        db.consume_opk("Sov_fresh", 8).unwrap();
        db.put_swarm("Sov_old", r#"["n1"]"#, 1).unwrap();
        db.put_swarm("Sov_fresh", r#"["n2"]"#, 2).unwrap();
        assert!(db.rate_allow("ip:old", 10, 60).unwrap());
        assert!(db.rate_allow("ip:fresh", 10, 60).unwrap());

        let now = Db::now();
        let aged = now - PREKEY_RETENTION_SECS - 10;
        let rate_aged = now - RATE_LIMIT_RETENTION_SECS - 10;
        {
            let conn = db.conn.lock().unwrap();
            conn.execute(
                "UPDATE prekeys SET updated_at=?1 WHERE sovereign_id='Sov_old'",
                params![aged],
            )
            .unwrap();
            conn.execute(
                "UPDATE used_opks SET used_at=?1 WHERE sovereign_id='Sov_old'",
                params![aged],
            )
            .unwrap();
            conn.execute(
                "UPDATE swarm_assign SET updated_at=?1 WHERE sovereign_id='Sov_old'",
                params![aged],
            )
            .unwrap();
            conn.execute(
                "UPDATE rate_limits SET window_start=?1 WHERE bucket='ip:old'",
                params![rate_aged],
            )
            .unwrap();
        }

        let purged = db.cleanup_expired_at(now).unwrap();
        assert!(purged >= 4, "expected aged rows purged, got {purged}");

        assert!(matches!(db.get_prekeys("Sov_old"), Err(DbError::NotFound)));
        assert_eq!(db.get_prekeys("Sov_fresh").unwrap(), b"{\"spk\":2}");
        assert!(matches!(db.get_swarm("Sov_old"), Err(DbError::NotFound)));
        assert_eq!(db.get_swarm("Sov_fresh").unwrap().1, 2);
        // Fresh OPK still blocks replay; aged marker gone so re-consume succeeds.
        assert!(matches!(
            db.consume_opk("Sov_fresh", 8),
            Err(DbError::Invalid)
        ));
        db.consume_opk("Sov_old", 7).unwrap();
        // Fresh rate bucket still present (count continues); aged vacuumed (new window).
        assert!(db.rate_allow("ip:fresh", 10, 60).unwrap());
        assert!(db.rate_allow("ip:old", 10, 60).unwrap());
    }

    #[test]
    fn guardian_hash_is_not_plaintext() {
        let tok = "high-entropy-token!";
        let h = hash_guardian_token(tok);
        assert_ne!(h.as_slice(), tok.as_bytes());
        assert!(ct_eq_32(&h, &hash_guardian_token(tok)));
        assert!(!ct_eq_32(&h, &hash_guardian_token("other-token-xxxxx")));
    }

    #[test]
    fn open_with_correct_key_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sov-sqlcipher-ok-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let key = [3u8; 32];
        {
            let db = Db::open(&dir, key).unwrap();
            db.store_message("m1", "s", b"ct", 120, "Sov_a").unwrap();
        }
        let db2 = Db::open(&dir, key).unwrap();
        assert_eq!(
            db2.get_messages_for_owner("s", "Sov_a", 10).unwrap().len(),
            1
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_key_fails_open() {
        let dir = std::env::temp_dir().join(format!("sov-sqlcipher-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let good = [1u8; 32];
        let bad = [2u8; 32];
        {
            let db = Db::open(&dir, good).unwrap();
            db.store_message("m1", "s", b"ct", 120, "Sov_a").unwrap();
        }
        let err = match Db::open(&dir, bad) {
            Err(e) => e,
            Ok(_) => panic!("expected wrong-key failure"),
        };
        assert!(
            matches!(err, DbError::WrongKey | DbError::Sqlite(_)),
            "expected wrong-key style error, got {err}"
        );
        // Error Display must not include the key material.
        let shown = err.to_string();
        assert!(!shown.contains(&hex::encode(good)));
        assert!(!shown.contains(&hex::encode(bad)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrate_from_plaintext_softgap() {
        let root = std::env::temp_dir().join(format!("sov-sqlcipher-mig-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plain_dir = root.join("plain");
        let enc_dir = root.join("enc");
        fs::create_dir_all(&plain_dir).unwrap();
        fs::create_dir_all(&enc_dir).unwrap();

        // Build a plaintext soft-gap DB using a raw Connection (no PRAGMA key).
        let plain_path = plain_dir.join("node.db");
        {
            let conn = Connection::open(&plain_path).unwrap();
            conn.execute_batch(
                r#"
                CREATE TABLE messages (
                  message_id TEXT PRIMARY KEY,
                  swarm_id TEXT NOT NULL,
                  ciphertext BLOB NOT NULL,
                  expires_at INTEGER NOT NULL,
                  delivered INTEGER NOT NULL DEFAULT 0
                );
                CREATE TABLE prekeys (
                  sovereign_id TEXT PRIMARY KEY,
                  bundle_sealed BLOB NOT NULL,
                  updated_at INTEGER NOT NULL
                );
                CREATE TABLE recovery_vaults (
                  vault_id TEXT PRIMARY KEY,
                  fragment_sealed BLOB NOT NULL,
                  expires_at INTEGER NOT NULL,
                  retrieved INTEGER NOT NULL DEFAULT 0
                );
                CREATE TABLE swarm_assign (
                  sovereign_id TEXT PRIMARY KEY,
                  nodes_json TEXT NOT NULL,
                  epoch INTEGER NOT NULL
                );
                "#,
            )
            .unwrap();
            conn.execute(
                "INSERT INTO messages VALUES ('m1','swarm',X'01',9999999999,0)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO swarm_assign VALUES ('Sov_a','[\"n1\"]',1)",
                [],
            )
            .unwrap();
        }

        let key = [9u8; 32];
        let db = Db::migrate_from_plaintext(&plain_path, &enc_dir, key).unwrap();
        // Legacy soft-gap rows have empty owner_id — not listable by a real owner.
        let msgs = db
            .get_messages_for_owner("swarm", "Sov_anyone", 10)
            .unwrap();
        assert!(msgs.is_empty());
        assert_eq!(db.get_messages("swarm", 10).unwrap().len(), 1);
        let (nodes, epoch) = db.get_swarm("Sov_a").unwrap();
        assert_eq!(nodes, "[\"n1\"]");
        assert_eq!(epoch, 1);

        // Encrypted file rejects wrong key.
        let bad = Db::open(&enc_dir, [0u8; 32]);
        assert!(bad.is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
