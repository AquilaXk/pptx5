import type { Pptx5WasmBridge, SessionHandle } from "../pptx5-bridge.js";
export declare const HOST_FONTS_CAPABILITY: unknown;
export declare const SHELL_FONTS_REASON: unknown;
export declare const MAX_HOST_FONT_BYTES: unknown;
export declare const FONT_REQUEST_TIMEOUT_MS: unknown;
export interface HostFontFaceMeta {
  readonly id: string;
  readonly family: string;
  readonly weight?: number;
  readonly style?: "normal" | "italic" | "oblique";
  readonly faceIndex?: number;
}
export interface HostFontSnapshot {
  readonly revision: string;
  readonly faces: readonly HostFontFaceMeta[];
}
export interface HostFontData {
  readonly bytes: ArrayBuffer;
  readonly faceIndex: number;
}
export type ShellFontsRequest =
  | {
      readonly schemaVersion: 1;
      readonly reason: typeof SHELL_FONTS_REASON;
      readonly requestId: number;
      readonly op: "list";
    }
export type ShellFontsSink = (request: ShellFontsRequest) => void;
export interface HostFontProvider {
  getSnapshot(signal?: AbortSignal): Promise<HostFontSnapshot>;
  readFace(face: string, revision: string, signal?: AbortSignal): Promise<HostFontData>;
  subscribe(listener: () => void): () => void;
}
export interface ShellFontBridge {
  readonly provider: HostFontProvider;
  readonly relay: {
    add(sink: ShellFontsSink): () => void;
  };
  reply(params: unknown): { readonly accepted: boolean };
  pendingCount(): number;
  dispose(): void;
}
export interface MessagePortLike {
  postMessage(message: unknown, transfer?: Transferable[]): void;
  addEventListener?(type: "message", listener: (ev: { readonly data: unknown }) => void): void;
  removeEventListener?(type: "message", listener: (ev: { readonly data: unknown }) => void): void;
  start?(): void;
}
export declare function createShellFontBridge(timeoutMs = FONT_REQUEST_TIMEOUT_MS): ShellFontBridge;
export interface HostFontSyncResult {
  readonly revision: string;
  readonly registered: number;
  readonly skipped: number;
  readonly families: readonly string[];
}
export declare function syncHostFontsIntoWasm(options:;
