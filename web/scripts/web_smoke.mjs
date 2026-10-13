/**
 * FEAT-058 Node smoke: verify WASM artifact + chat against local node.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(__dirname, "..");
const base = (process.env.SOVEREIGN_NODE_URL || "http://127.0.0.1:18443").replace(
  /\/$/,
  "",
);

const wasmPath = path.join(root, "src/wasm-pkg/sovereign_wasm_bg.wasm");
readFileSync(wasmPath);
console.log("OK: wasm artifact present (identity: cargo test -p sovereign-wasm)");

const health = await fetch(`${base}/health`);
if (!health.ok) throw new Error("health failed");
const cipher = new Uint8Array([0xee, 0x2e, 0x01, 0x02]);
const hex = Buffer.from(cipher).toString("hex");
const mid = `webn-${Date.now()}`;
const post = await fetch(`${base}/api/v1/messages`, {
  method: "POST",
  headers: { "content-type": "application/json" },
  body: JSON.stringify({
    message_id: mid,
    swarm_id: "web-smoke",
    ciphertext_hex: hex,
    ttl_secs: 60,
  }),
});
if (!post.ok) throw new Error(`post ${post.status}`);
const get = await fetch(`${base}/api/v1/messages/by-swarm/web-smoke`);
const arr = await get.json();
if (!arr.some((m) => m.ciphertext_hex === hex)) throw new Error("mismatch");
console.log("OK: web chat smoke send+receive ciphertext");
console.log("OK: FEAT-058 web smoke");
