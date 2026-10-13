/* tslint:disable */
/* eslint-disable */
export const memory: WebAssembly.Memory;
export const devicesList: () => [number, number, number];
export const devicesRevoke: (a: number, b: number) => [number, number];
export const identityGenerateSeal: (a: number, b: number) => [number, number, number];
export const identityUnseal: (a: number, b: number, c: number, d: number) => [number, number, number, number];
export const pairingAcceptOffer: (a: number, b: number) => [number, number, number];
export const pairingComplete: (a: number, b: number, c: number, d: number) => [number, number, number, number];
export const pairingCreateOffer: (a: number, b: number) => [number, number, number, number];
export const __wbindgen_exn_store: (a: number) => void;
export const __externref_table_alloc: () => number;
export const __wbindgen_externrefs: WebAssembly.Table;
export const __externref_table_dealloc: (a: number) => void;
export const __wbindgen_malloc: (a: number, b: number) => number;
export const __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
export const __wbindgen_free: (a: number, b: number, c: number) => void;
export const __wbindgen_start: () => void;
