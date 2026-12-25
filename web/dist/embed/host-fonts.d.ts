import type { Pptx5WasmBridge, SessionHandle } from "../pptx5-bridge.js";
export declare const HOST_FONTS_CAPABILITY: unknown;
export declare const MAX_HOST_FONT_BYTES: unknown;
export interface HostFontDescriptor {
  readonly family: string;
  readonly face: string;
  readonly faceIndex: number;
  readonly bold: boolean;
  readonly italic: boolean;
  readonly revision: number;
}
export interface HostFontListRequest {
  readonly reason: "shell_fonts";
  readonly requestId: string;
  readonly op: "list";
  readonly revision?: number;
}
export interface HostFontReadRequest {
  readonly reason: "shell_fonts";
  readonly requestId: string;
  readonly op: "read";
  readonly face: string;
  readonly revision: number;
}
export type HostFontRequest = HostFontListRequest | HostFontReadRequest;
export interface HostFontResponse {
  readonly reason: "shell_fonts_response";
  readonly requestId: string;
  readonly ok: boolean;
  readonly error?: string;
  readonly revision?: number;
  readonly fonts?: readonly HostFontDescriptor[];
  readonly face?: string;
  readonly faceIndex?: number;
  readonly family?: string;
  readonly bold?: boolean;
  readonly italic?: boolean;
  readonly buffer?: ArrayBuffer;
}
export interface MessagePortLike {
  postMessage(message: unknown, transfer?: Transferable[]): void;
  addEventListener?(type: "message", listener: (ev: { readonly data: unknown }) => void): void;
  removeEventListener?(type: "message", listener: (ev: { readonly data: unknown }) => void): void;
  start?(): void;
}
export declare class HostFontBridgeClient {
  public constructor(port: MessagePortLike);
  public handleIncomingMessage(data: unknown): boolean;
  public listFonts(timeoutMs = 5000): Promise<readonly HostFontDescriptor[]>;
  public readFont(
    face: string,
    revision = this.currentRevision,
    timeoutMs = 10_000,
  ): Promise<;
  public syncFacesIntoWasm(options:;
  public dispose(): void;
}
