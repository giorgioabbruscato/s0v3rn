/** Mandatory emergency-web security warning (FEAT-058). */

export function SecurityGate({ onAccept }) {
  return (
    <div className="gate" data-testid="security-gate">
      <div className="gate-card">
        <h1>Emergency web — limited trust</h1>
        <p>You must acknowledge these risks before continuing:</p>
        <ul>
          <li>Browser tabs are a weaker security boundary than mobile/desktop OS keystores.</li>
          <li>Extensions, screenshots, and shared machines can expose session material.</li>
          <li>Use only against a node you control locally; never production cloud by default.</li>
          <li>Cryptography runs in Rust/WASM — do not paste keys into the page console.</li>
          <li>This client is for emergency access, not daily primary use.</li>
        </ul>
        <button type="button" data-testid="accept-risk" onClick={onAccept}>
          I understand — continue
        </button>
      </div>
    </div>
  );
}
