# Security Audit Report

## Project: SovereignChat (s0v3rn)
## Stack: Rust (Axum REST, Tonic gRPC, SQLite+SQLCipher), Flutter mobile, Tauri desktop, React+WASM emergency web
## Date: 2026-10-14
## Method: OWASP Top 10 (2021) source-code review per `owasp-audit` skill
## Scope note: Prioritized `server/` authz + input + data layers, `crates/sovereign-crypto`, federation/IPFS network clients, desktop/web entry points. Deferred: full mobile OS plugin matrix, exhaustive WASM browser threat surface, Tauri capability ACL deep-dive (noted under Deferred).

### ICM context loaded
- Layer 1: `CONTEXT.md`
- Layer 2: `stages/03_verify/CONTEXT.md`
- Layer 3 (only as listed): `_config/architecture.md`, `_config/conventions.md`, `_config/testing.md`, plus work-item FEAT/ADR samples (`FEAT-038`, `FEAT-041`, `ADR-003`)

### Summary
- Total findings: **22** (excl. Info notes; A07 guardian-token overlaps A01 recovery and is not double-counted)
- Critical: **3** | High: **6** | Medium: **10** | Low: **3** | Info: **4**

### Items checked and found clean
- **A03 Injection (SQL / command / primary XSS):** parameterized `rusqlite` queries throughout `server/src/db.rs`; no user-input `Command::` / `eval` in server; desktop UI uses `textContent` for message/contact strings.
- **Secret-prefix sweep:** no `sk_live_`, `ghp_`, `AKIA…`, `sk-ant-`, or PEM private keys in tracked source (default DB hex key is a separate A02 finding).
- **Crypto hygiene (partial):** Argon2id PIN KDF, AES-256-GCM, `OsRng`/`getrandom`, `zeroize` on secrets in `sovereign-crypto`; SQLCipher at-rest in `Db::open`.
- **npm audit (`web/`, `desktop/`):** 0 vulnerabilities (`--omit=dev`).

### Disposition legend
Findings below are **Deferred** (not fixed in this audit). Severities are unchanged by deferral.

---

## A01: Broken Access Control — Findings

#### [CRITICAL] A01: Unauthenticated message retrieve/delete (IDOR)
**File:** `server/src/api/messages.rs:15-17`, `51-77`
**CWE:** CWE-639 / CWE-862

**Description:** REST routes for store, retrieve-by-swarm, and delete-by-id have no authentication or ownership check. Any network client that can reach the node can list ciphertext for an arbitrary `swarm_id` or delete any `message_id`. Knowing or guessing swarm IDs yields offline ciphertext (and enables targeted DoS of delivery).

**Vulnerable Code:**
```rust
.route("/api/v1/messages/by-swarm/{swarm_id}", get(retrieve))
.route("/api/v1/messages/{message_id}", delete(delete_msg))
// retrieve/delete call db with path params only — no authn/authz
```

**Remediation:**
- Require proof of swarm membership (e.g. signed capability / onion delivery receipt / mutual TLS node identity) before retrieve/delete.
- Prefer uniform `404` for missing *and* unauthorized resources.
- Bind delete to the storing swarm + presenter proof, not bare `message_id`.

**Verification:** Against a running node with known `swarm_id` `s1` containing a message: `curl -s http://127.0.0.1:8443/api/v1/messages/by-swarm/s1` must return **401/403/404** without credentials (today returns `200` + array). `DELETE /api/v1/messages/m1` without credentials must not return `204`.

---

#### [CRITICAL] A01: Prekey upload without identity proof (account takeover of X3DH)
**File:** `server/src/api/prekeys.rs:27-43`
**CWE:** CWE-862 / CWE-284

**Description:** `POST /api/v1/prekeys/upload` accepts any `sovereign_id` and `INSERT OR REPLACE`s the bundle. An attacker can overwrite a victim’s published prekeys and become the MitM for new sessions. Comment notes clients verify SPK signatures, but the attacker supplies a self-consistent forged bundle.

**Vulnerable Code:**
```rust
state.db.put_prekeys(&body.sovereign_id, &bytes)...
```

**Remediation:**
- Require Ed25519 signature over the bundle keyed to the claimed identity (or challenge-response) before replace.
- Reject replace unless previous bundle’s identity key matches or a rotation proof is present.
- Rate-limit by client network identity, not only `sovereign_id`.

**Verification:** Upload bundle for `Sov_victim` from an unauthenticated client, then `GET /api/v1/prekeys/Sov_victim` — must fail without proof (today succeeds).

---

#### [CRITICAL] A01: Recovery vault retrieve has no guardian authorization
**File:** `server/src/api/recovery.rs:31-60`
**CWE:** CWE-306 / CWE-862

**Description:** `POST` requires a non-empty `guardian_token` but never stores or verifies it. `GET /api/v1/recovery/vault/{vault_id}` returns the sealed fragment to anyone who knows/guesses `vault_id`. FEAT-041 documents “guardian token” but implementation is security theater.

**Vulnerable Code:**
```rust
if body.guardian_token.is_empty() {
    return Err(StatusCode::UNAUTHORIZED);
}
// token discarded — never hashed/stored
// retrieve path: take_vault(vault_id) with no token parameter
```

**Remediation:**
- Store `HMAC(server_pepper, guardian_token)` at create; require token on retrieve; compare with constant-time equality.
- Bind vault_id to high-entropy unguessable values; rate-limit retrieve.
- Prefer guardian cryptographic unseal (client-side) so the node never holds usable fragments without guardian crypto (align with `sovereign_crypto::guardian`).

**Verification:** Create vault with token `A`, retrieve with no token and with wrong token — both must fail (today no-token GET succeeds).

---

#### [HIGH] A01: Unauthenticated swarm rotate / federation / gRPC mutations
**File:** `server/src/api/swarm.rs:50-66`, `server/src/api/federation.rs:37-87`, `server/src/grpc.rs:58-129`
**CWE:** CWE-862

**Description:** Anyone can rewrite swarm assignments, accept federation handshakes (reputation write), relay ciphertext into local storage, and call gRPC `route_message` / `report_node_status` / `request_pre_key` with no node mutual auth.

**Remediation:**
- Mutual TLS or signed node attestations on gRPC and federation.
- Admin/operator auth for `swarm/rotate`.
- Disable federation by default until peer allowlists + DPA + auth are real.

**Verification:** Unauthenticated `POST /api/v1/swarm/rotate` and `POST /federation/v1/handshake` must be rejected when auth is enabled; gRPC without client cert must fail when `grpc_tls.require=true` and mTLS is configured.

---

#### [HIGH] A01: Unauthenticated push token registration
**File:** `server/src/api/push.rs:33-46`
**CWE:** CWE-862

**Description:** `POST /api/v1/devices/push` accepts arbitrary `device_id` / `push_token` with no device proof, enabling token overwrite and wake spam to victim devices once providers are live.

**Remediation:** Bind registration to device-signed challenge; require replace proof for existing `device_id`.

**Verification:** Register `device_id=d1`, then overwrite from another client without proof — must fail.

---

## A02: Cryptographic Failures — Findings

#### [HIGH] A02: Hardcoded default SQLCipher key in shipped config
**File:** `server/config/default.toml:8`, `docker-compose.federation.yml:21`, `server/Dockerfile:9`
**CWE:** CWE-798

**Description:** A fixed 32-byte hex `db_key_hex` is committed and copied into the container image. Any deployment that forgets `SOVEREIGN_DB_KEY_HEX` encrypts at rest with a public key.

**Vulnerable Code:**
```toml
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
```

**Remediation:**
- Refuse start if key equals the documented example (or is empty); require env/secret mount.
- Generate ephemeral key only for explicit `dev` profile.
- Rotate keys for any environment that used the sample.

**Verification:** Start node with default.toml unchanged — process must exit with config error. Compose without override must fail closed.

---

#### [HIGH] A02: Cleartext REST + optional gRPC TLS on public binds
**File:** `server/config/default.toml:3-14`, `server/src/main.rs:57-64`, `server/src/grpc.rs:152-156`
**CWE:** CWE-319

**Description:** REST serves plaintext HTTP; `grpc_tls.require` defaults to `false`; binds default to `0.0.0.0`. Network observers can read/modify API traffic (ciphertext still E2EE, but metadata, prekeys, vault fragments, push tokens are exposed).

**Remediation:**
- Terminate TLS 1.3 for REST (or reverse proxy with HSTS) in production profiles.
- Default `grpc_tls.require=true` for non-loopback binds; refuse `0.0.0.0` without TLS.
- Document loopback-only cleartext as the sole exception.

**Verification:** With production profile, `curl -v http://…:8443/health` must fail (HTTPS-only); gRPC plaintext to public interface must not listen.

---

#### [MEDIUM] A02: Weak PIN minimum length
**File:** `desktop/src/lib.rs:54`, `crates/sovereign-wasm/src/lib.rs:25`, `mobile/lib/identity/identity_ffi_bridge.dart:29`
**CWE:** CWE-521

**Description:** PIN accepted at length ≥ 4. Argon2id helps but online/offline guessing of 4-digit PINs remains practical if sealed blobs are stolen from device storage.

**Remediation:** Enforce ≥ 8 (or 6 + digit complexity / rate-limited unlock with progressive delay + wipe after N failures). Document entropy guidance in UX.

**Verification:** Creating identity with PIN `1234` must fail policy check.

---

## A03: Injection — Clean

Checked: raw SQL / string-concat queries (`server/src/db.rs` uses `params![]`); `Command::` usage limited to test helpers (`sovereign-network` testnet `ps`); XSS sinks in `desktop/ui/index.html` (message/contact paths use `textContent`; static-preview `innerHTML` only injects fixed markup then sets text via `textContent`); no `dangerouslySetInnerHTML` / `v-html` in web React sources reviewed; no Mongo/`$where`.

Found no confirmed injection issues in prioritized layers.

---

## A04: Insecure Design — Findings

#### [HIGH] A04: Antispam / PoW not enforced on server message API
**File:** `server/src/api/messages.rs:39-48` (client libs in `crates/sovereign-crypto/src/pow.rs`, `antispam.rs`)
**CWE:** CWE-770 / CWE-841

**Description:** Client crates implement PoW and stranger rate limits, but the node accepts arbitrary ciphertext POSTs with no PoW proof, size cap, or IP rate limit. Enables storage/bandwidth exhaustion and spam at the dumb-node layer.

**Remediation:** Require verified PoW attached to store requests; enforce max ciphertext bytes; apply IP/token-bucket limits independent of client honesty.

**Verification:** Flood `POST /api/v1/messages` without PoW — must receive `429`/`400` after policy (today unlimited `201`).

---

#### [MEDIUM] A04: Prekey rate limit keyed only by attacker-chosen ID
**File:** `server/src/api/prekeys.rs:59-65`
**CWE:** CWE-770

**Description:** Buckets are `up:{sovereign_id}` / `dl:{sovereign_id}`. Attackers rotate IDs to bypass limits; victims can be lockout-DoS’d by exhausting their bucket from elsewhere. Comment claims “IP-equivalent” but no IP is used.

**Remediation:** Key by authenticated client / remote IP (+ optional ID); never use a shared `'unknown'` fallback; refuse if identity missing.

**Verification:** 101 uploads under distinct `sovereign_id` values from one IP must trip IP limit.

---

#### [MEDIUM] A04: Unbounded ciphertext size and client-chosen TTL
**File:** `server/src/api/messages.rs:24-26`, `server/src/db.rs:236-239`
**CWE:** CWE-400

**Description:** No max length on `ciphertext_hex`; `ttl_secs` is attacker-chosen (`i64`) with no clamp. Large bodies + long TTL fill disk; extreme values risk expiry arithmetic edge cases.

**Remediation:** Cap ciphertext (e.g. ≤ 64 KiB matching onion packet policy); clamp TTL to `1..=86400` (or config max).

**Verification:** POST multi-MB hex and `ttl_secs=10_000_000` must return `400`.

---

#### [MEDIUM] A04: Federation lookup defaults to claiming home for unknown IDs
**File:** `server/src/api/federation.rs:135-140`
**CWE:** CWE-451

**Description:** If local swarm miss and peers miss, the node returns itself as `home_server` for any `sovereign_id`. Enables routing confusion / phishing of clients that trust lookup.

**Remediation:** Return `404` when unknown; only claim home for IDs with local assignment proof.

**Verification:** `GET /federation/v1/user/lookup?sovereign_id=Sov_never` must not advertise this node as home.

---

## A05: Security Misconfiguration — Findings

#### [MEDIUM] A05: No HTTP security headers on Axum REST
**File:** `server/src/api/mod.rs:16-26`
**CWE:** CWE-693

**Description:** Router has no HSTS, CSP, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, or `Permissions-Policy`. Federation enabled by default compounds exposure.

**Remediation:** Add `tower-http` `SetResponseHeader` / security middleware with baseline headers from OWASP skill table; default `federation.enabled=false`.

**Verification:** `curl -I https://node/health` must include `Strict-Transport-Security`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` (or CSP `frame-ancestors`).

---

#### [MEDIUM] A05: Tauri CSP allows `'unsafe-inline'` scripts
**File:** `desktop/src-tauri/tauri.conf.json:21`
**CWE:** CWE-1021

**Description:** `script-src 'self' 'unsafe-inline'` weakens XSS containment in the WebView.

**Remediation:** Remove inline scripts; use nonces/hashes; tighten CSP to `script-src 'self'`.

**Verification:** Page with inline `<script>` must be blocked by CSP after fix.

---

#### [LOW] A05: gRPC maps DB errors to `Status::internal(e.to_string())`
**File:** `server/src/grpc.rs:74`, `111`
**CWE:** CWE-209

**Description:** Internal SQLite/crypto error strings may leak to clients.

**Remediation:** Map to opaque `internal` without `e.to_string()`; log server-side with redaction.

**Verification:** Force DB failure; client status message must not include sqlite internals.

---

## A06: Vulnerable Components — Findings

#### [HIGH] A06: `sharks` 0.5.0 Shamir bias (RUSTSEC-2024-0398)
**File:** `Cargo.toml` / `crates/sovereign-crypto` (dependency), advisory: https://rustsec.org/advisories/RUSTSEC-2024-0398
**CWE:** CWE-1240

**Description:** `cargo audit` reports polynomial coefficient bias in secret sharing. SovereignChat uses `sharks` for recovery shares — relevant to guardian/Shamir security. No fixed upgrade upstream.

**Remediation:** Replace with a reviewed Shamir implementation (or fork with unbiased coefficients); add property tests; treat recovery vaults as higher residual risk until replaced.

**Verification:** `cargo audit` no longer lists RUSTSEC-2024-0398 for the recovery path crate; cryptanalysis/tests document coefficient distribution.

---

#### [MEDIUM] A06: `rustls` 0.23.45 multiple advisories
**File:** `Cargo.lock` (`rustls` 0.23.45)
**CWE:** CWE-200 / CWE-327

**Description:** RUSTSEC-2026-0346 (Debug impls may expose TLS secrets — Medium), plus Low issues 0347–0349. Used via reqwest/tonic TLS paths.

**Remediation:** Bump to `rustls >= 0.23.46`; avoid `Debug` logging of rustls session types.

**Verification:** `cargo update -p rustls` → `cargo audit` clean for these IDs.

---

#### [LOW] A06: Unmaintained / unsound transitive warnings
**File:** `Cargo.lock` (`instant`, `proc-macro-error`, `rustls-pemfile`, `glib`, `lru`)
**CWE:** CWE-1104

**Description:** `cargo audit` warnings (unmaintained/unsound). Reachability of `glib`/`lru` unsound APIs in production paths not fully proven — flagged Low / Potential.

**Remediation:** Track transitive upgrades; exclude unused feature graphs where possible.

**Verification:** Re-run `cargo audit`; triage each warning for reachability.

**Also checked:** `npm audit --omit=dev` in `web/` and `desktop/` → 0 vulnerabilities (Info).

---

## A07: Identification and Authentication Failures — Findings

#### [CRITICAL] A07: Guardian token is non-secret gate (overlaps A01 recovery)
**File:** `server/src/api/recovery.rs:35-37`
**CWE:** CWE-287 / CWE-308

**Description:** Presence check only; no storage, hashing, or constant-time compare. Effectively no authentication for vault create beyond “send any non-empty string,” and none for retrieve.

**Remediation:** See A01 recovery finding — implement real token verifier or eliminate server-held fragments.

**Verification:** Same as A01 recovery verification.

---

#### [MEDIUM] A07: Weak unlock PIN policy (client)
**File:** `desktop/src/lib.rs:54` (and WASM/mobile mirrors)
**CWE:** CWE-521

**Description:** See A02 PIN finding — authentication to local sealed identity is weak by length policy.

**Remediation:** Stronger PIN/passphrase policy + lockout.

**Verification:** Sub-policy PINs rejected.

---

**Note:** Traditional password-login sessions are intentionally absent (anonymous crypto IDs). Server API authentication absence is primarily catalogued under A01; A07 captures credential-quality and fake-token issues.

---

## A08: Software and Data Integrity Failures — Findings

#### [MEDIUM] A08: Thin CI / no automated dependency gate
**File:** `.github/workflows/mobile-device-builds.yml` (workflow_dispatch only; no Rust `cargo audit` / supply-chain job)
**CWE:** CWE-829 / CWE-494

**Description:** Cargo.lock exists (good), but CI does not continuously audit Rust deps or pin Action SHAs beyond major tags. Mobile workflow disabled for automatic push/PR.

**Remediation:** Add scheduled `cargo audit` + `npm audit` workflow; pin Actions to full SHAs; re-enable checks when public.

**Verification:** PR introducing a known vulnerable crate version fails CI.

---

#### [LOW] A08: Federation HTTP client follows redirects
**File:** `server/src/federation_client.rs:34-37`
**CWE:** CWE-601 (adjacent) / CWE-918 (adjacent)

**Description:** `redirect::Policy::limited(3)` can follow peer responses to unexpected hosts if a peer is compromised (operator trust model). Prefer `Policy::none()` for federation.

**Remediation:** Disable redirects; pin allowlisted peer bases.

**Verification:** Peer `302` to off-allowlist host must not be followed.

---

## A09: Security Logging and Monitoring Failures — Findings

#### [MEDIUM] A09: No security-relevant authz or vault access logs
**File:** `server/src/api/*.rs`, `server/src/main.rs` (only TTL cleanup / listen logs)
**CWE:** CWE-778

**Description:** No structured logging for denied access, vault create/retrieve, prekey replace, or federation handshake failures. Push code carefully avoids logging tokens (good), but operational detection is missing.

**Remediation:** Log security events with opaque IDs (no tokens/ciphertext/PII); alert on volume anomalies.

**Verification:** Failed vault retrieve and prekey overwrite attempts emit redacted audit records.

---

## A10: Server-Side Request Forgery — Findings

#### [MEDIUM] A10: Potential — Desktop/web node URL fetch after user ack
**File:** `desktop/src/wave_a.rs:104-122`, `desktop/src-tauri/src/commands.rs:148-163`, `web/src/chatSmoke.js:7-10`
**CWE:** CWE-918

**Description:** After `ack_insecure_http`, the app will HTTP-fetch attacker-influenced URLs (health/smoke). Host parse is shallow (no blocklist for link-local, metadata IPs, decimal IPs). Risk is primarily local-network SSRF from a compromised/phishing UX, not unauthenticated server SSRF. Server federation/IPFS URLs are operator-configured (lower SSRF from end users).

**Remediation:** Enforce allowlist schemes/hosts; block metadata/CGNAT/link-local; optional HTTPS-only without ack for non-loopback; pin resolved IPs.

**Verification:** `http://169.254.169.254/` and `http://2130706433/` must be rejected by `parse_node_url` even with ack.

---

#### Server outbound (federation/IPFS)
Checked `FederationClient::normalize_base` and `LiveIpfsClient::new` — only `http(s)` prefix validation, peers from config/env. **Not** end-user SSRF on the node itself when operators control config. Residual: compromised/malicious peer URL in env — treat as Accepted Risk only with private network + peer allowlist documentation.

---

## Prioritized Remediation Plan

1. **Immediate (Critical):** Authenticate/authorize message + prekey + recovery APIs; implement real guardian token verify or remove server fragments; stop shipping default DB keys.
2. **This week (High):** mTLS/signed node auth for federation/gRPC/swarm; TLS defaults for non-loopback; server PoW + size/TTL/rate limits; replace or mitigate `sharks`; bump `rustls`.
3. **Scheduled (Medium/Low):** Security headers, PIN policy, CSP tighten, CI `cargo audit`, redirect policy, audit logging, desktop URL SSRF hardening.

---

## Deferred (out of depth this pass)
- Native mobile Keychain/Keystore plugin correctness beyond Dart wrappers
- Full browser XSS/CSP audit of emergency web beyond `App.jsx` / smoke
- Tauri 2 capability/ACL allowlist review
- Live FCM/APNs provider auth (marked soft-gap in code)
- Exhaustive second-opinion adversarial pass with alternate reviewer (recommended per skill)

---

## Category status rollup

| ID | Category | Status |
|----|----------|--------|
| A01 | Broken Access Control | **Findings** |
| A02 | Cryptographic Failures | **Findings** |
| A03 | Injection | **Clean** |
| A04 | Insecure Design | **Findings** |
| A05 | Security Misconfiguration | **Findings** |
| A06 | Vulnerable Components | **Findings** |
| A07 | Identification and Authentication Failures | **Findings** |
| A08 | Software and Data Integrity Failures | **Findings** |
| A09 | Security Logging and Monitoring Failures | **Findings** |
| A10 | Server-Side Request Forgery | **Findings** (Potential desktop; server operator-URL residual) |

**N/A categories:** none (all Top 10 categories apply to this messenger stack).
