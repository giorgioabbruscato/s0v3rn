//! SQLite persistence with schema migrations and TTL cleanup.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::{params, Connection};
use thiserror::Error;

/// Shared DB handle.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
    key: [u8; 32],
}

/// DB errors.
#[derive(Debug, Error)]
pub enum DbError {
    /// SQLite.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Crypto.
    #[error("db crypto")]
    Crypto,
    /// Lock.
    #[error("db lock poisoned")]
    Lock,
    /// Not found.
    #[error("not found")]
    NotFound,
    /// Bad input.
    #[error("invalid parameter")]
    Invalid,
}

impl Db {
    /// Open (or create) database under `data_dir/node.db` and migrate.
    pub fn open(data_dir: &Path, key: [u8; 32]) -> Result<Self, DbError> {
        std::fs::create_dir_all(data_dir).map_err(|_| DbError::Invalid)?;
        let path = data_dir.join("node.db");
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
            key,
        };
        db.migrate()?;
        Ok(db)
    }

    /// In-memory DB for tests.
    pub fn open_memory(key: [u8; 32]) -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
            key,
        };
        db.migrate()?;
        Ok(db)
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
              delivered INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS prekeys (
              sovereign_id TEXT PRIMARY KEY,
              bundle_sealed BLOB NOT NULL,
              updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS used_opks (
              sovereign_id TEXT NOT NULL,
              opk_id INTEGER NOT NULL,
              PRIMARY KEY (sovereign_id, opk_id)
            );
            CREATE TABLE IF NOT EXISTS swarm_assign (
              sovereign_id TEXT PRIMARY KEY,
              nodes_json TEXT NOT NULL,
              epoch INTEGER NOT NULL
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
              retrieved INTEGER NOT NULL DEFAULT 0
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
        Ok(())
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

    /// Store encrypted message blob.
    pub fn store_message(
        &self,
        message_id: &str,
        swarm_id: &str,
        ciphertext: &[u8],
        ttl_secs: i64,
    ) -> Result<(), DbError> {
        if message_id.is_empty() || swarm_id.is_empty() || ciphertext.is_empty() {
            return Err(DbError::Invalid);
        }
        let expires = Self::now() + ttl_secs;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO messages(message_id, swarm_id, ciphertext, expires_at, delivered)
             VALUES (?1,?2,?3,?4,0)",
            params![message_id, swarm_id, ciphertext, expires],
        )?;
        Ok(())
    }

    /// Retrieve undelivered non-expired messages for swarm.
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

    /// Purge expired rows (messages + vaults).
    pub fn cleanup_expired(&self) -> Result<u64, DbError> {
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let a = conn.execute("DELETE FROM messages WHERE expires_at<=?1", params![now])? as u64;
        let b = conn.execute(
            "DELETE FROM recovery_vaults WHERE expires_at<=?1 OR retrieved=1",
            params![now],
        )? as u64;
        Ok(a + b)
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
            "INSERT OR IGNORE INTO used_opks(sovereign_id, opk_id) VALUES (?1,?2)",
            params![sovereign_id, opk_id],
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
            "INSERT OR REPLACE INTO swarm_assign(sovereign_id, nodes_json, epoch) VALUES (?1,?2,?3)",
            params![sovereign_id, nodes_json, epoch as i64],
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

    /// Create recovery vault fragment (24h TTL hard-coded).
    pub fn create_vault(&self, vault_id: &str, fragment: &[u8]) -> Result<(), DbError> {
        let sealed = self.seal(fragment)?;
        let expires = Self::now() + 24 * 60 * 60;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR REPLACE INTO recovery_vaults(vault_id, fragment_sealed, expires_at, retrieved)
             VALUES (?1,?2,?3,0)",
            params![vault_id, sealed, expires],
        )?;
        Ok(())
    }

    /// Retrieve vault fragment once (marks retrieved).
    pub fn take_vault(&self, vault_id: &str) -> Result<Vec<u8>, DbError> {
        let now = Self::now();
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let (sealed, expires, retrieved): (Vec<u8>, i64, i64) = conn
            .query_row(
                "SELECT fragment_sealed, expires_at, retrieved FROM recovery_vaults WHERE vault_id=?1",
                params![vault_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(|_| DbError::NotFound)?;
        if retrieved != 0 || expires <= now {
            let _ = conn.execute(
                "DELETE FROM recovery_vaults WHERE vault_id=?1",
                params![vault_id],
            );
            return Err(DbError::NotFound);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_prekey_vault_flow() {
        let key = [7u8; 32];
        let db = Db::open_memory(key).unwrap();
        db.store_message("m1", "swarm-a", b"cipher", 60).unwrap();
        let got = db.get_messages("swarm-a", 10).unwrap();
        assert_eq!(got.len(), 1);
        db.ack_message("m1").unwrap();
        db.delete_message("m1").unwrap();
        assert!(db.delete_message("m1").is_err());
        db.put_prekeys("Sov_x", b"{\"ok\":true}").unwrap();
        assert_eq!(db.get_prekeys("Sov_x").unwrap(), b"{\"ok\":true}");
        db.consume_opk("Sov_x", 1).unwrap();
        assert!(db.consume_opk("Sov_x", 1).is_err());
        db.create_vault("v1", b"frag").unwrap();
        assert_eq!(db.take_vault("v1").unwrap(), b"frag");
        assert!(db.take_vault("v1").is_err());
        assert!(db.rate_allow("ip:1", 2, 60).unwrap());
        assert!(db.rate_allow("ip:1", 2, 60).unwrap());
        assert!(!db.rate_allow("ip:1", 2, 60).unwrap());
        let _ = db.cleanup_expired().unwrap();
    }
}
