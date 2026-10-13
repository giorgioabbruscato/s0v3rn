//! IPFS backends for Large-tier off-swarm ciphertext (FEAT-033 stub + FEAT-049 live Kubo).
//!
//! Upload **ciphertext only**. Logs never include payload bytes, CIDs with user PII, or keys.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tracing::{debug, warn};

use crate::StorageError;

/// Default file TTL (matches message TTL: 24h).
pub const DEFAULT_FILE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// In-memory IPFS stand-in (no network). Used by unit tests without a daemon.
#[derive(Debug, Default)]
pub struct IpfsStub {
    blobs: HashMap<String, (Vec<u8>, Instant)>,
}

impl IpfsStub {
    /// Empty stub.
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `data`, return a deterministic CID-like id. Respects `ttl` from `now`.
    pub fn put(&mut self, data: &[u8], ttl: Duration, now: Instant) -> Result<String, StorageError> {
        if data.is_empty() {
            return Err(StorageError::InvalidParameter);
        }
        let cid = format!("bafy{}", hex::encode(&data[..data.len().min(8)]));
        self.blobs.insert(cid.clone(), (data.to_vec(), now + ttl));
        Ok(cid)
    }

    /// Retrieve by CID if not expired.
    pub fn get(&mut self, cid: &str, now: Instant) -> Result<Vec<u8>, StorageError> {
        self.purge(now);
        self.blobs
            .get(cid)
            .map(|(d, _)| d.clone())
            .ok_or(StorageError::NotFound)
    }

    /// Delete immediately.
    pub fn delete(&mut self, cid: &str) -> Result<(), StorageError> {
        if self.blobs.remove(cid).is_some() {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    fn purge(&mut self, now: Instant) {
        self.blobs.retain(|_, (_, exp)| *exp > now);
    }
}

/// Live Kubo HTTP API client (`/api/v0/add`, `/cat`, `/pin/rm`).
///
/// # Examples
///
/// ```no_run
/// use std::time::{Duration, Instant};
/// use sovereign_storage::ipfs::LiveIpfsClient;
/// let client = LiveIpfsClient::new("http://127.0.0.1:5001").unwrap();
/// let cid = client.put(b"ciphertext", Duration::from_secs(60), Instant::now()).unwrap();
/// let _ = client.get(&cid, Instant::now()).unwrap();
/// ```
///
/// # Errors
///
/// [`StorageError::IpfsUnreachable`], [`StorageError::IpfsTimeout`],
/// [`StorageError::IpfsUnexpectedResponse`], [`StorageError::NotFound`].
///
/// # Security
///
/// Sends caller-provided bytes as-is (must already be E2EE ciphertext). Never logs body bytes.
#[derive(Debug, Clone)]
pub struct LiveIpfsClient {
    api_base: String,
    timeout: Duration,
}

#[derive(Debug, Deserialize)]
struct AddResponse {
    #[serde(rename = "Hash")]
    hash: String,
}

impl LiveIpfsClient {
    /// Construct from Kubo API base URL (e.g. `http://127.0.0.1:5001`).
    pub fn new(api_base: impl Into<String>) -> Result<Self, StorageError> {
        let api_base = api_base.into().trim().trim_end_matches('/').to_string();
        if api_base.is_empty()
            || !(api_base.starts_with("http://") || api_base.starts_with("https://"))
        {
            return Err(StorageError::InvalidParameter);
        }
        Ok(Self {
            api_base,
            timeout: Duration::from_secs(15),
        })
    }

    /// Override HTTP timeout (tests / slow links).
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    fn client(&self) -> Result<reqwest::blocking::Client, StorageError> {
        reqwest::blocking::Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(|_| StorageError::Backend)
    }

    /// Probe whether the peer answers `/api/v0/id` (no payload logged).
    pub fn reachable(&self) -> bool {
        let url = format!("{}/api/v0/id", self.api_base);
        match self.client().and_then(|c| {
            c.post(&url)
                .send()
                .map_err(|e| map_reqwest(e))
        }) {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }

    /// Store ciphertext via Kubo `add` (pinned). TTL is enforced by the app via [`Self::delete`].
    pub fn put(&self, data: &[u8], _ttl: Duration, _now: Instant) -> Result<String, StorageError> {
        if data.is_empty() {
            return Err(StorageError::InvalidParameter);
        }
        let url = format!("{}/api/v0/add?pin=true", self.api_base);
        debug!(target: "sovereign_storage::ipfs", %url, bytes = data.len(), "ipfs add");
        let part = reqwest::blocking::multipart::Part::bytes(data.to_vec())
            .file_name("blob")
            .mime_str("application/octet-stream")
            .map_err(|_| StorageError::Backend)?;
        let form = reqwest::blocking::multipart::Form::new().part("file", part);
        let resp = self
            .client()?
            .post(&url)
            .multipart(form)
            .send()
            .map_err(map_reqwest)?;
        if !resp.status().is_success() {
            warn!(target: "sovereign_storage::ipfs", status = %resp.status(), "ipfs add failed");
            return Err(StorageError::IpfsUnexpectedResponse);
        }
        let body: AddResponse = resp.json().map_err(|_| StorageError::IpfsUnexpectedResponse)?;
        if body.hash.is_empty() {
            return Err(StorageError::IpfsUnexpectedResponse);
        }
        Ok(body.hash)
    }

    /// Fetch by CID via Kubo `cat`.
    pub fn get(&self, cid: &str, _now: Instant) -> Result<Vec<u8>, StorageError> {
        if cid.is_empty() {
            return Err(StorageError::InvalidParameter);
        }
        let url = format!("{}/api/v0/cat?arg={}", self.api_base, urlencoding_cid(cid)?);
        debug!(target: "sovereign_storage::ipfs", %url, "ipfs cat");
        let resp = self
            .client()?
            .post(&url)
            .send()
            .map_err(map_reqwest)?;
        if resp.status().as_u16() == 404 || resp.status().as_u16() == 500 {
            // Kubo often returns 500 for missing blocks.
            return Err(StorageError::NotFound);
        }
        if !resp.status().is_success() {
            warn!(target: "sovereign_storage::ipfs", status = %resp.status(), "ipfs cat failed");
            return Err(StorageError::IpfsUnexpectedResponse);
        }
        let bytes = resp.bytes().map_err(|_| StorageError::IpfsUnexpectedResponse)?;
        Ok(bytes.to_vec())
    }

    /// Best-effort unpin (`pin/rm`). Missing pins → [`StorageError::NotFound`].
    pub fn delete(&self, cid: &str) -> Result<(), StorageError> {
        if cid.is_empty() {
            return Err(StorageError::InvalidParameter);
        }
        let url = format!(
            "{}/api/v0/pin/rm?arg={}&recursive=true",
            self.api_base,
            urlencoding_cid(cid)?
        );
        debug!(target: "sovereign_storage::ipfs", %url, "ipfs pin rm");
        let resp = self
            .client()?
            .post(&url)
            .send()
            .map_err(map_reqwest)?;
        if resp.status().is_success() {
            return Ok(());
        }
        let status = resp.status();
        let text = resp.text().unwrap_or_default();
        if text.to_ascii_lowercase().contains("not pinned")
            || text.to_ascii_lowercase().contains("not found")
            || status.as_u16() == 404
        {
            return Err(StorageError::NotFound);
        }
        warn!(target: "sovereign_storage::ipfs", %status, "ipfs pin rm failed");
        Err(StorageError::IpfsUnexpectedResponse)
    }
}

fn urlencoding_cid(cid: &str) -> Result<String, StorageError> {
    // CIDs (base32/base58) are URL-safe; reject characters that could alter the query.
    if cid.is_empty() || !cid.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(StorageError::InvalidParameter);
    }
    Ok(cid.to_string())
}

fn map_reqwest(err: reqwest::Error) -> StorageError {
    if err.is_timeout() {
        StorageError::IpfsTimeout
    } else if err.is_connect() {
        StorageError::IpfsUnreachable
    } else {
        StorageError::IpfsUnreachable
    }
}

/// Selectable backend: stub (unit tests) or live Kubo HTTP API.
#[derive(Debug)]
pub enum IpfsStore {
    /// In-memory stub.
    Stub(IpfsStub),
    /// Live Kubo/HTTP API peer.
    Live(LiveIpfsClient),
}

impl IpfsStore {
    /// Stub backend.
    pub fn stub() -> Self {
        Self::Stub(IpfsStub::new())
    }

    /// Live backend from API base URL.
    pub fn live(api_base: impl Into<String>) -> Result<Self, StorageError> {
        Ok(Self::Live(LiveIpfsClient::new(api_base)?))
    }

    /// Put ciphertext; returns CID.
    pub fn put(&mut self, data: &[u8], ttl: Duration, now: Instant) -> Result<String, StorageError> {
        match self {
            Self::Stub(s) => s.put(data, ttl, now),
            Self::Live(c) => c.put(data, ttl, now),
        }
    }

    /// Get ciphertext by CID.
    pub fn get(&mut self, cid: &str, now: Instant) -> Result<Vec<u8>, StorageError> {
        match self {
            Self::Stub(s) => s.get(cid, now),
            Self::Live(c) => c.get(cid, now),
        }
    }

    /// Delete / unpin.
    pub fn delete(&mut self, cid: &str) -> Result<(), StorageError> {
        match self {
            Self::Stub(s) => s.delete(cid),
            Self::Live(c) => c.delete(cid),
        }
    }
}

/// Minimal Kubo-shaped HTTP mock for offline live-client tests (not a real daemon).
pub struct MockKubo {
    addr: String,
    #[allow(dead_code)]
    blobs: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    _join: Option<std::thread::JoinHandle<()>>,
}

impl MockKubo {
    /// Bind `127.0.0.1:0` and serve `/api/v0/{id,add,cat,pin/rm}`.
    pub fn spawn() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = format!("http://{}", listener.local_addr().expect("addr"));
        let blobs: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(HashMap::new()));
        let blobs_t = Arc::clone(&blobs);
        let join = std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = handle_mock(stream, &blobs_t);
            }
        });
        Self {
            addr,
            blobs,
            _join: Some(join),
        }
    }

    /// API base URL for [`LiveIpfsClient::new`].
    pub fn api_base(&self) -> &str {
        &self.addr
    }
}

fn handle_mock(
    mut stream: std::net::TcpStream,
    blobs: &Mutex<HashMap<String, Vec<u8>>>,
) -> std::io::Result<()> {
    let mut buf = [0u8; 65536];
    let n = stream.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");
    if first.contains("/api/v0/id") {
        return write_json(&mut stream, 200, r#"{"ID":"mock"}"#);
    }
    if first.contains("/api/v0/add") {
        let data = extract_multipart_file(&buf[..n]).unwrap_or_default();
        if data.is_empty() {
            return write_json(&mut stream, 400, r#"{"Message":"bad add"}"#);
        }
        let cid = format!("bafymock{}", hex::encode(&data[..data.len().min(4)]));
        blobs.lock().expect("lock").insert(cid.clone(), data);
        let json = format!(r#"{{"Name":"blob","Hash":"{cid}","Size":"1"}}"#);
        return write_json(&mut stream, 200, &json);
    }
    if first.contains("/api/v0/cat") {
        let cid = query_arg(first, "arg").unwrap_or_default();
        let map = blobs.lock().expect("lock");
        if let Some(data) = map.get(&cid) {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                data.len()
            );
            stream.write_all(header.as_bytes())?;
            stream.write_all(data)?;
            return Ok(());
        }
        return write_json(&mut stream, 500, r#"{"Message":"not found"}"#);
    }
    if first.contains("/api/v0/pin/rm") {
        let cid = query_arg(first, "arg").unwrap_or_default();
        let mut map = blobs.lock().expect("lock");
        if map.remove(&cid).is_some() {
            return write_json(&mut stream, 200, r#"{"Pins":[]}"#);
        }
        return write_json(&mut stream, 500, r#"{"Message":"not pinned"}"#);
    }
    write_json(&mut stream, 404, r#"{"Message":"no"}"#)
}

fn extract_multipart_file(req: &[u8]) -> Option<Vec<u8>> {
    // Locate the file part (name=file / filename=blob), then bytes until next boundary.
    let marker = b"filename=\"blob\"";
    let start = find_subslice(req, marker).or_else(|| find_subslice(req, b"name=\"file\""))?;
    let after = &req[start..];
    let hdr_end = find_subslice(after, b"\r\n\r\n")?;
    let content = &after[hdr_end + 4..];
    let end = find_subslice(content, b"\r\n--").unwrap_or(content.len());
    Some(content[..end].to_vec())
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn query_arg(line: &str, key: &str) -> Option<String> {
    let path = line.split_whitespace().nth(1)?;
    let q = path.split('?').nth(1)?;
    for pair in q.split('&') {
        let mut it = pair.splitn(2, '=');
        if it.next()? == key {
            return Some(it.next().unwrap_or("").to_string());
        }
    }
    None
}

fn write_json(stream: &mut std::net::TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_ttl_delete() {
        let mut ipfs = IpfsStub::new();
        let now = Instant::now();
        let cid = ipfs.put(b"large-file", DEFAULT_FILE_TTL, now).unwrap();
        assert_eq!(ipfs.get(&cid, now).unwrap(), b"large-file");
        assert!(ipfs
            .get(&cid, now + DEFAULT_FILE_TTL + Duration::from_secs(1))
            .is_err());
        let cid2 = ipfs.put(b"x", Duration::from_secs(60), now).unwrap();
        ipfs.delete(&cid2).unwrap();
        assert!(ipfs.delete(&cid2).is_err());
        assert!(ipfs.put(b"", Duration::from_secs(1), now).is_err());
    }

    #[test]
    fn live_client_against_mock_kubo() {
        let mock = MockKubo::spawn();
        // Give listener a tick.
        std::thread::sleep(Duration::from_millis(20));
        let client = LiveIpfsClient::new(mock.api_base())
            .unwrap()
            .with_timeout(Duration::from_secs(5));
        assert!(client.reachable());
        let now = Instant::now();
        let cid = client.put(b"cipher-large", Duration::from_secs(60), now).unwrap();
        assert!(cid.starts_with("bafymock"));
        assert_eq!(client.get(&cid, now).unwrap(), b"cipher-large");
        client.delete(&cid).unwrap();
        assert!(matches!(
            client.get(&cid, now),
            Err(StorageError::NotFound | StorageError::IpfsUnexpectedResponse)
        ));
    }

    #[test]
    fn live_rejects_bad_url() {
        assert!(LiveIpfsClient::new("").is_err());
        assert!(LiveIpfsClient::new("ftp://nope").is_err());
    }

    #[test]
    fn store_enum_stub_path() {
        let mut store = IpfsStore::stub();
        let now = Instant::now();
        let cid = store.put(b"x", Duration::from_secs(10), now).unwrap();
        assert_eq!(store.get(&cid, now).unwrap(), b"x");
    }
}
