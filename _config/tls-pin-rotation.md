# TLS SPKI pin rotation (TASK-090)

Home-node HTTPS clients pin **SubjectPublicKeyInfo** (SPKI) SHA-256 digests
(standard Base64), not whole certificates. Leaf cert renewal with the **same**
key pair does not require a pin change.

## Compute a pin

```bash
# From PEM certificate:
openssl x509 -in node.pem -pubkey -noout \
  | openssl pkey -pubin -outform der \
  | openssl dgst -sha256 -binary \
  | openssl base64 -A
echo
```

Store the output as the **primary** or **backup** pin in the mobile Node settings
UI (or `NodeConfig.tlsPins`).

## Rotation procedure

1. Generate the **next** key pair / CSR on the node; obtain its SPKI pin (`P_new`).
2. In the app (all clients), set pins to `primary=P_current`, `backup=P_new` (or
   add `P_new` via overlap) and ship / instruct operators to update settings.
3. Deploy the new certificate/key on the node.
4. After all clients have `P_new`, flip `primary=P_new`, `backup=P_next` (or keep
   `P_current` as backup until the next cycle).
5. Never remove the only matching pin before the node presents that SPKI.

## Failure modes

| Symptom | Likely cause |
|---------|----------------|
| Health / chat fails with pin mismatch | MITM (custom CA), wrong node, or pin not rotated |
| `PIN_REQUIRED` | HTTPS URL without primary+backup pins (release) |
| Lab `http://127.0.0.1` works | Cleartext loopback — pins not used |

## Residuals

- **mTLS** (client certificates) deferred unless an ADR requires it — server TLS
  remains FEAT-048; capability auth covers API auth (FEAT-078).
- Android NSC static `pin-set` is unsuitable for arbitrary self-host hostnames;
  pinning is enforced in the Dart HTTPS client (`createPinnedHttpClient`).
- Device lab: mitmproxy with user CA must fail handshake when pins are set.

## Related

- TASK-090, FEAT-087, FEAT-077, FEAT-048
- `mobile/lib/network/spki_pinning.dart`, `pinned_http_client.dart`
