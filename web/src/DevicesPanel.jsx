import { useCallback, useState } from "react";
import {
  devicesList,
  devicesRevoke,
  pairingAcceptOffer,
  pairingComplete,
  pairingCreateOffer,
} from "./wasm.js";

/** Link / list / revoke devices via WASM ECDH pairing (FEAT-059). */
export function DevicesPanel() {
  const [label, setLabel] = useState("device-b");
  const [offerQr, setOfferQr] = useState("");
  const [acceptQr, setAcceptQr] = useState("");
  const [responseWire, setResponseWire] = useState("");
  const [devices, setDevices] = useState([]);
  const [msg, setMsg] = useState("");

  const refresh = useCallback(async () => {
    const list = await devicesList();
    setDevices(Array.from(list || []));
  }, []);

  async function onCreateOffer() {
    try {
      const qr = await pairingCreateOffer(label || "device");
      setOfferQr(qr);
      setMsg("Offer ready — scan/paste on peer, then complete with response");
      await refresh();
    } catch (e) {
      setMsg(`FAIL: ${e?.message || e}`);
    }
  }

  async function onAccept() {
    try {
      const out = await pairingAcceptOffer(acceptQr.trim());
      setResponseWire(out.response);
      setMsg(`Accepted device ${out.device_id} — return response to primary`);
      await refresh();
    } catch (e) {
      setMsg(`FAIL: ${e?.message || e}`);
    }
  }

  async function onComplete() {
    try {
      const id = await pairingComplete(responseWire.trim(), label || "device");
      setMsg(`Linked ${id}`);
      setOfferQr("");
      await refresh();
    } catch (e) {
      setMsg(`FAIL: ${e?.message || e}`);
    }
  }

  async function onRevoke(id) {
    try {
      await devicesRevoke(id);
      setMsg(`Revoked ${id}`);
      await refresh();
    } catch (e) {
      setMsg(`FAIL: ${e?.message || e}`);
    }
  }

  return (
    <div className="panel" data-testid="devices-panel">
      <h2>Devices (multi-device sync)</h2>
      <p className="muted">
        QR + ECDH pairing in WASM. Conflict: higher version wins; tie → higher device id. Target
        sync &lt;30s.
      </p>
      <label htmlFor="dev-label">Peer label</label>
      <input
        id="dev-label"
        data-testid="device-label"
        value={label}
        onChange={(e) => setLabel(e.target.value)}
      />
      <button className="primary" data-testid="device-link" type="button" onClick={onCreateOffer}>
        Link (create offer QR)
      </button>
      {offerQr ? (
        <pre className="qr" data-testid="device-offer-qr">
          {offerQr}
        </pre>
      ) : null}
      <label htmlFor="accept-qr">Accept offer (peer)</label>
      <input
        id="accept-qr"
        data-testid="device-accept-qr"
        value={acceptQr}
        onChange={(e) => setAcceptQr(e.target.value)}
        placeholder="sovdev1:…"
      />
      <button type="button" data-testid="device-accept" onClick={onAccept}>
        Accept offer
      </button>
      <label htmlFor="response-wire">Complete (primary)</label>
      <input
        id="response-wire"
        data-testid="device-response"
        value={responseWire}
        onChange={(e) => setResponseWire(e.target.value)}
        placeholder="sovdevr1:…"
      />
      <button type="button" data-testid="device-complete" onClick={onComplete}>
        Complete pairing
      </button>
      <button type="button" data-testid="device-refresh" onClick={refresh}>
        Refresh list
      </button>
      <ul data-testid="device-list">
        {devices.map((d) => (
          <li key={d.id}>
            {d.label} <code>{d.id}</code> {d.revoked ? "(revoked)" : ""}
            {!d.revoked ? (
              <button type="button" data-testid={`device-revoke-${d.id}`} onClick={() => onRevoke(d.id)}>
                Revoke
              </button>
            ) : null}
          </li>
        ))}
      </ul>
      <p className="status" data-testid="device-status">
        {msg}
      </p>
    </div>
  );
}
