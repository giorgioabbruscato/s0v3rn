/* tslint:disable */
/* eslint-disable */

/**
 * JSON array of `{ id, label, revoked }`.
 */
export function devicesList(): any;

/**
 * Revoke a linked device by hex id.
 */
export function devicesRevoke(device_id_hex: string): void;

/**
 * Generate identity, seal with PIN, return JSON `{ public_id, sealed_hex }`.
 */
export function identityGenerateSeal(pin: string): any;

/**
 * Unseal sealed_hex with PIN; returns public_id.
 */
export function identityUnseal(sealed_hex: string, pin: string): string;

/**
 * Accept offer QR; returns JSON `{ response, device_id }` (response is wire for primary).
 */
export function pairingAcceptOffer(qr: string): any;

/**
 * Primary completes pairing with acceptor response wire; links device in registry.
 */
export function pairingComplete(response_wire: string, label: string): string;

/**
 * Create a QR pairing offer; stores primary ephemeral until `pairingComplete`.
 */
export function pairingCreateOffer(label: string): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly devicesList: () => [number, number, number];
    readonly devicesRevoke: (a: number, b: number) => [number, number];
    readonly identityGenerateSeal: (a: number, b: number) => [number, number, number];
    readonly identityUnseal: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly pairingAcceptOffer: (a: number, b: number) => [number, number, number];
    readonly pairingComplete: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly pairingCreateOffer: (a: number, b: number) => [number, number, number, number];
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
