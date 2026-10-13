/** Local-node ciphertext smoke (no plaintext / PII logs). */

export function defaultNodeUrl() {
  return import.meta.env.VITE_SOVEREIGN_NODE_URL || "http://127.0.0.1:8443";
}

export async function health(base) {
  const url = `${base.replace(/\/$/, "")}/health`;
  const res = await fetch(url);
  return res.ok;
}

export async function ciphertextRoundtrip(base, cipherBytes) {
  const root = base.replace(/\/$/, "");
  const hex = [...cipherBytes].map((b) => b.toString(16).padStart(2, "0")).join("");
  const mid = `web-${hex.slice(0, 8)}`;
  const post = await fetch(`${root}/api/v1/messages`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      message_id: mid,
      swarm_id: "web-smoke",
      ciphertext_hex: hex,
      ttl_secs: 60,
    }),
  });
  if (!post.ok) throw new Error("Send failed");
  const get = await fetch(`${root}/api/v1/messages/by-swarm/web-smoke`);
  if (!get.ok) throw new Error("Fetch failed");
  const arr = await get.json();
  return Array.isArray(arr) && arr.some((m) => m.ciphertext_hex === hex);
}
