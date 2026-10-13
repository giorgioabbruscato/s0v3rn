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

export async function pairingCreateOffer(label) {
  const mod = await loadWasm();
  return mod.pairingCreateOffer(label);
}

export async function pairingAcceptOffer(qr) {
  const mod = await loadWasm();
  return mod.pairingAcceptOffer(qr);
}

export async function pairingComplete(responseWire, label) {
  const mod = await loadWasm();
  return mod.pairingComplete(responseWire, label);
}

export async function devicesList() {
  const mod = await loadWasm();
  return mod.devicesList();
}

export async function devicesRevoke(deviceIdHex) {
  const mod = await loadWasm();
  return mod.devicesRevoke(deviceIdHex);
}
