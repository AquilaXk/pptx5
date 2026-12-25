import {
import {
export declare const PPTX5_EMBED_PROTOCOL_VERSION: unknown;
export declare const PPTX5_MAX_LOAD_BYTES: unknown;
export declare const PPTX5_EMBED_CAPABILITIES: unknown;
export declare function isUsableParentOrigin(origin: string): boolean;
export interface Pptx5ConnectHandshake {
  readonly type: "pptx5-connect";
  readonly version: 1;
  readonly sessionId: string;
  readonly capabilities?: readonly string[];
}
export interface Pptx5RpcRequest {
  readonly type: "pptx5-request";
  readonly id: string | number;
  readonly method: string;
  readonly params?: Record<string, unknown>;
}
export interface Pptx5RpcResponse {
  readonly type: "pptx5-response";
  readonly id: string | number;
  readonly ok: boolean;
  readonly result?: unknown;
  readonly error?: string;
}
export interface Pptx5EmbedEvent {
  readonly type: "pptx5-event";
  readonly event:
    | "ready"
    | "shell_fonts"
    | "shell_shortcut"
    | "shell_command"
    | "document-change-events-v1";
  readonly payload: Record<string, unknown>;
}
export interface ChromeVisibilityState {
  toolbar: boolean;
  filmstrip: boolean;
  statusBar: boolean;
  theme: "light" | "dark" | "system";
}
export interface ShellContextState {
  locale: string;
  theme: "light" | "dark" | "system";
  readOnly: boolean;
  hostCapabilities: readonly string[];
}
export interface CaretRectPx {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
  readonly visible: boolean;
}
export interface Pptx5DocumentState {
  readonly open: boolean;
  readonly dirty: boolean;
  readonly revision: number;
  readonly savedRevision: number;
  readonly slideCount: number;
  readonly activeSlideIndex: number;
  readonly dpi: number;
}
export interface Pptx5ShellShortcutPayload {
  readonly reason: "shell_shortcut";
  readonly shortcut: string;
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly shiftKey?: boolean;
  readonly altKey?: boolean;
}
export interface Pptx5ShellCommandPayload {
  readonly reason: "shell_command";
  readonly command: string;
  readonly args?: Record<string, unknown>;
}
export interface Pptx5EmbedHooks {
  readonly onShellShortcut?: (payload: Pptx5ShellShortcutPayload) => void;
  readonly onShellCommand?: (payload: Pptx5ShellCommandPayload) => void;
}
export declare function isValidConnectHandshake(value: unknown): value is Pptx5ConnectHandshake;
export declare class Pptx5EmbedRuntime {
  public constructor(options:;
  public getFontBridge(): ShellFontBridge;
  public getChromeState(): ChromeVisibilityState;
  public getShellContext(): ShellContextState;
  public isDragOver(): boolean;
  public setCaretRect(rect: CaretRectPx): void;
  public setCaretRectProvider(provider: (() => CaretRectPx) | undefined): void;
  public onChromeChange(listener: (c: ChromeVisibilityState) => void): () => void;
  public onDragOverChange(listener: (active: boolean) => void): () => void;
  public emitShellShortcut(shortcut: string, meta?: Record<string, unknown>): void;
  public emitShellCommand(command: string, args?: Record<string, unknown>): void;
  public getDocumentState(): Pptx5DocumentState;
  public handleMessage(data: unknown): Promise<void>;
  public dispose(): void;
}
export declare function attachHostShellWindowHost(options:;
