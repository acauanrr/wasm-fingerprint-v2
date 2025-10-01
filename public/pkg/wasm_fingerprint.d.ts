/* tslint:disable */
/* eslint-disable */
/**
 * Função exportada para JavaScript - Canvas Fingerprinting
 */
export function get_canvas_fingerprint(): string;
/**
 * Função exportada para JavaScript - WebGL Fingerprinting
 */
export function get_webgl_fingerprint(): any;
/**
 * Função exportada para JavaScript - Audio Fingerprinting conforme o guia
 */
export function get_audio_fingerprint(): Promise<number>;
/**
 * Função exportada para JavaScript - Audio Fingerprinting com hash SHA-256
 */
export function get_audio_fingerprint_hash(): Promise<string>;
/**
 * Função exportada para JavaScript
 */
export function get_browser_fingerprint(): string;
/**
 * Log de detalhes da janela
 */
export function log_window_details(): void;
/**
 * Coletor principal de fingerprint
 */
export class FingerprintCollector {
  free(): void;
  [Symbol.dispose](): void;
  constructor();
  /**
   * Coleta o fingerprint completo (Proposta A)
   */
  collect_fingerprint(): Promise<string>;
  /**
   * Retorna o hash composto do fingerprint
   */
  get_fingerprint_hash(): string;
  /**
   * Envia fingerprint para o servidor
   */
  send_to_server(endpoint: string): Promise<string>;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly get_canvas_fingerprint: (a: number) => void;
  readonly get_webgl_fingerprint: (a: number) => void;
  readonly get_audio_fingerprint: () => number;
  readonly get_audio_fingerprint_hash: () => number;
  readonly get_browser_fingerprint: (a: number) => void;
  readonly __wbg_fingerprintcollector_free: (a: number, b: number) => void;
  readonly fingerprintcollector_new: (a: number) => void;
  readonly fingerprintcollector_collect_fingerprint: (a: number) => number;
  readonly fingerprintcollector_get_fingerprint_hash: (a: number, b: number) => void;
  readonly fingerprintcollector_send_to_server: (a: number, b: number, c: number) => number;
  readonly log_window_details: () => void;
  readonly __wbindgen_export_0: (a: number, b: number) => number;
  readonly __wbindgen_export_1: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_export_2: (a: number) => void;
  readonly __wbindgen_export_3: WebAssembly.Table;
  readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
  readonly __wbindgen_export_4: (a: number, b: number, c: number) => void;
  readonly __wbindgen_export_5: (a: number, b: number, c: number) => void;
  readonly __wbindgen_export_6: (a: number, b: number, c: number, d: number) => void;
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
