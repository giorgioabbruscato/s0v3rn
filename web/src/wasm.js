/** Load emergency WASM crypto (FEAT-058). Never reimplement crypto in JS. */

let ready = null;

export async function loadWasm() {
  if (ready) return ready;
  ready = (async () => {
    const mod = await import("./wasm-pkg/sovereign_wasm.js");
    await mod.default();
    return mod;
  })();
  return ready;
}

export async function identityGenerateSeal(pin) {
  const mod = await loadWasm();
  return mod.identityGenerateSeal(pin);
}

export async function identityUnseal(sealedHex, pin) {
  const mod = await loadWasm();
  return mod.identityUnseal(sealedHex, pin);
}
