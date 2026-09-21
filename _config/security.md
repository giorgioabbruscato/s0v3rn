# Security (Layer 3)

- CSPRNG only for keys, nonces, and security-sensitive IDs. Never use non-crypto `rand` for secrets.
- Constant-time comparison for secrets and authentication tags.
- No hardcoded secrets. Never log PII, keys, seeds, tokens, or message plaintext.
- TLS 1.3 on all external links; node-to-node uses mTLS per Accepted ADRs.
- Fail secure: user-facing and logged errors must not leak sensitive data.
- Keys stay in OS keychain/keystore/enclave; the server is a dumb relay for E2EE payloads.
- Crypto primitives live only in Rust (`sovereign-crypto` / FFI / WASM). UI must not reimplement cryptography.
