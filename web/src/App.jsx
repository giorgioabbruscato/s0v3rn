import { useState } from "react";
import { DevicesPanel } from "./DevicesPanel.jsx";
import { SecurityGate } from "./SecurityGate.jsx";
import { identityGenerateSeal, identityUnseal } from "./wasm.js";
import { ciphertextRoundtrip, defaultNodeUrl, health } from "./chatSmoke.js";

const SESSION_KEY = "sov_emergency_ack_v1";

export function App() {
  const [acked, setAcked] = useState(() => sessionStorage.getItem(SESSION_KEY) === "1");
  const [pin, setPin] = useState("");
  const [publicId, setPublicId] = useState("");
  const [sealedHex, setSealedHex] = useState("");
  const [status, setStatus] = useState("Idle");
  const [nodeUrl, setNodeUrl] = useState(defaultNodeUrl());

  if (!acked) {
    return (
      <SecurityGate
        onAccept={() => {
          sessionStorage.setItem(SESSION_KEY, "1");
          setAcked(true);
        }}
      />
    );
  }

  async function onCreate() {
    setStatus("Sealing via WASM…");
    try {
      const out = await identityGenerateSeal(pin);
      setPublicId(out.public_id);
      setSealedHex(out.sealed_hex);
      sessionStorage.setItem("sov_sealed_hex", out.sealed_hex);
      sessionStorage.setItem("sov_public_id", out.public_id);
      setStatus("Identity sealed (sessionStorage holds sealed blob only)");
    } catch (e) {
      setStatus(`FAIL: ${e?.message || e || "Unlock failed"}`);
    }
  }

  async function onRestore() {
    setStatus("Unsealing via WASM…");
    try {
      const hex = sealedHex || sessionStorage.getItem("sov_sealed_hex") || "";
      const id = await identityUnseal(hex, pin);
      setPublicId(id);
      setStatus("Restored public_id from sealed blob");
    } catch (e) {
      setStatus(`FAIL: ${e?.message || e || "Unlock failed"}`);
    }
  }

  async function onChatSmoke() {
    setStatus("Chat smoke…");
    try {
      if (!(await health(nodeUrl))) {
        setStatus("Node unreachable (start local sovereign-node)");
        return;
      }
      const ok = await ciphertextRoundtrip(nodeUrl, new Uint8Array([0xee, 0x2e, 0x01, 0x02]));
      setStatus(ok ? "PASS: send+receive ciphertext" : "FAIL: mismatch");
    } catch {
      setStatus("FAIL: network error");
    }
  }

  return (
    <div className="shell">
      <h1>SovereignChat</h1>
      <p>Emergency web client — limited trust. Crypto in Rust/WASM only.</p>
      <div className="banner">
        Ephemeral session. Prefer mobile/desktop for primary use. See{" "}
        <code>web/THREAT_MODEL.md</code>.
      </div>
      <div className="panel">
        <label htmlFor="pin">PIN</label>
        <input
          id="pin"
          data-testid="pin"
          type="password"
          value={pin}
          onChange={(e) => setPin(e.target.value)}
          autoComplete="off"
        />
        <button className="primary" data-testid="create" type="button" onClick={onCreate}>
          Create &amp; seal (WASM)
        </button>{" "}
        <button className="primary" data-testid="restore" type="button" onClick={onRestore}>
          Restore
        </button>
        <p className="status" data-testid="public-id">
          public_id: {publicId || "—"}
        </p>
      </div>
      <div className="panel">
        <label htmlFor="node">Local node URL</label>
        <input
          id="node"
          data-testid="node-url"
          value={nodeUrl}
          onChange={(e) => setNodeUrl(e.target.value)}
        />
        <button className="primary" data-testid="chat-smoke" type="button" onClick={onChatSmoke}>
          Run 1:1 ciphertext smoke
        </button>
      </div>
      <DevicesPanel />
      <p className="status" data-testid="status">
        {status}
      </p>
    </div>
  );
}
