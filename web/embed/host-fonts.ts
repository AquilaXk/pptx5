/**
 * Host Office Shell `host-fonts-v1` (PD-128) Host Font Bridge for `pptx5`.
 *
 * Implements the exact host office shell wire format:
 *   - Outbound `shell_fonts` requests:
 *       `{ schemaVersion: 1, reason: "shell_fonts", requestId: <safe int>, op: "list" }`
 *       `{ schemaVersion: 1, reason: "shell_fonts", requestId: <safe int>, op: "read", face, revision }`
 *   - Inbound `hostFontsReply` RPC payloads:
 *       `{ requestId, list?: { revision, faces }, data?: { bytes: ArrayBuffer, faceIndex }, error?: string }`
 *   - Validates the 64 MiB Fail-Closed byte limit and registers font bytes directly into
 *     `pptx5_register_font_staged` (and optionally browser `FontFace` / `document.fonts`).
 */

import type { Pptx5WasmBridge, SessionHandle } from "../pptx5-bridge";

export const HOST_FONTS_CAPABILITY = "host-fonts-v1" as const;
export const SHELL_FONTS_REASON = "shell_fonts" as const;
export const MAX_HOST_FONT_BYTES = 64 * 1024 * 1024;
export const FONT_REQUEST_TIMEOUT_MS = 20_000;

const REPLY_KEYS: readonly string[] = ["requestId", "list", "data", "error"];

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
  | {
      readonly schemaVersion: 1;
      readonly reason: typeof SHELL_FONTS_REASON;
      readonly requestId: number;
      readonly op: "read";
      readonly face: string;
      readonly revision: string;
    };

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

interface PendingWaiter {
  readonly resolve: (reply: Record<string, unknown>) => void;
  readonly reject: (err: Error) => void;
  readonly cleanup: () => void;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFaceMeta(value: unknown): value is HostFontFaceMeta {
  return (
    isRecord(value) &&
    typeof value["id"] === "string" &&
    (value["id"] as string).length > 0 &&
    typeof value["family"] === "string" &&
    (value["family"] as string).length > 0
  );
}

function isSnapshotShape(
  value: Record<string, unknown>,
): value is Record<string, unknown> & HostFontSnapshot {
  return (
    typeof value["revision"] === "string" &&
    (value["revision"] as string).length > 0 &&
    Array.isArray(value["faces"]) &&
    (value["faces"] as unknown[]).every(isFaceMeta)
  );
}

export function createShellFontBridge(timeoutMs = FONT_REQUEST_TIMEOUT_MS): ShellFontBridge {
  const sinks = new Set<ShellFontsSink>();
  const waiting = new Map<number, PendingWaiter>();
  let lastId = 0;

  function ask(
    buildRequest: (requestId: number) => ShellFontsRequest,
    signal?: AbortSignal,
  ): Promise<Record<string, unknown>> {
    if (signal?.aborted) {
      return Promise.reject(new Error("Host font request aborted"));
    }
    if (sinks.size === 0) {
      return Promise.reject(new Error("No shell font sink is attached"));
    }
    const requestId = ++lastId;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => settleError(new Error(`Host font request ${requestId} timed out`)),
        timeoutMs,
      );
      const onAbort = (): void => {
        settleError(new Error("Host font request aborted"));
      };
      const cleanup = (): void => {
        clearTimeout(timer);
        if (signal) {
          signal.removeEventListener("abort", onAbort);
        }
        waiting.delete(requestId);
      };
      const settleError = (err: Error): void => {
        cleanup();
        reject(err);
      };
      if (signal) {
        signal.addEventListener("abort", onAbort, { once: true });
      }
      waiting.set(requestId, {
        resolve: (reply) => {
          cleanup();
          resolve(reply);
        },
        reject: settleError,
        cleanup,
      });
      const message = buildRequest(requestId);
      for (const sink of sinks) {
        sink(message);
      }
    });
  }

  const provider: HostFontProvider = {
    async getSnapshot(signal?: AbortSignal): Promise<HostFontSnapshot> {
      const reply = await ask(
        (requestId) => ({
          schemaVersion: 1,
          reason: SHELL_FONTS_REASON,
          requestId,
          op: "list",
        }),
        signal,
      );
      const listVal = reply["list"];
      if (!isRecord(listVal) || !isSnapshotShape(listVal)) {
        throw new Error("Shell sent an invalid host font list");
      }
      return listVal;
    },

    async readFace(face: string, revision: string, signal?: AbortSignal): Promise<HostFontData> {
      if (!face || !revision) {
        throw new Error("readFace requires non-empty face id and revision");
      }
      const reply = await ask(
        (requestId) => ({
          schemaVersion: 1,
          reason: SHELL_FONTS_REASON,
          requestId,
          op: "read",
          face,
          revision,
        }),
        signal,
      );
      const data = reply["data"];
      if (
        !isRecord(data) ||
        !(data["bytes"] instanceof ArrayBuffer) ||
        data["bytes"].byteLength === 0 ||
        data["bytes"].byteLength > MAX_HOST_FONT_BYTES ||
        !Number.isSafeInteger(data["faceIndex"]) ||
        (data["faceIndex"] as number) < 0
      ) {
        throw new Error("Shell sent invalid or oversized host font data");
      }
      return {
        bytes: data["bytes"] as ArrayBuffer,
        faceIndex: data["faceIndex"] as number,
      };
    },

    subscribe(): () => void {
      return () => {};
    },
  };

  return {
    provider,
    relay: {
      add(sink: ShellFontsSink): () => void {
        sinks.add(sink);
        return () => {
          sinks.delete(sink);
        };
      },
    },
    reply(params: unknown): { readonly accepted: boolean } {
      if (!isRecord(params)) {
        throw new Error("hostFontsReply params must be an object");
      }
      for (const key of Object.keys(params)) {
        if (!REPLY_KEYS.includes(key)) {
          throw new Error(`hostFontsReply params contains unknown field: ${key}`);
        }
      }
      const requestId = params["requestId"];
      if (!Number.isSafeInteger(requestId)) {
        throw new Error("hostFontsReply requestId must be a safe integer");
      }
      const waiter = waiting.get(requestId as number);
      if (!waiter) {
        return { accepted: false };
      }
      if (typeof params["error"] === "string") {
        waiter.reject(new Error(`Shell refused host font request: ${params["error"]}`));
      } else {
        waiter.resolve(params);
      }
      return { accepted: true };
    },
    pendingCount(): number {
      return waiting.size;
    },
    dispose(): void {
      for (const [, waiter] of waiting) {
        waiter.cleanup();
        waiter.reject(new Error("ShellFontBridge disposed"));
      }
      waiting.clear();
      sinks.clear();
    },
  };
}

export interface HostFontSyncResult {
  readonly revision: string;
  readonly registered: number;
  readonly skipped: number;
  readonly families: readonly string[];
}

export async function syncHostFontsIntoWasm(options: {
  readonly bridge: Pptx5WasmBridge;
  readonly handle: SessionHandle;
  readonly provider: HostFontProvider;
  readonly faces?: readonly string[];
  readonly registerBrowserFontFace?: boolean;
  readonly loadedCache?: Set<string>;
  readonly signal?: AbortSignal;
}): Promise<HostFontSyncResult> {
  const snapshot = await options.provider.getSnapshot(options.signal);
  const wanted = options.faces ? new Set(options.faces.map((f) => f.toLowerCase())) : null;
  const families: string[] = [];
  let registered = 0;
  let skipped = 0;

  for (const face of snapshot.faces) {
    if (
      wanted !== null &&
      !wanted.has(face.family.toLowerCase()) &&
      !wanted.has(face.id.toLowerCase())
    ) {
      continue;
    }
    const cacheKey = `${options.handle}:${face.id}:${snapshot.revision}`;
    if (options.loadedCache?.has(cacheKey)) {
      skipped += 1;
      continue;
    }
    const fontData = await options.provider.readFace(face.id, snapshot.revision, options.signal);
    const bytesCopy = new Uint8Array(fontData.bytes);
    const bold = (face.weight ?? 400) >= 600;
    const italic = face.style === "italic" || face.style === "oblique";
    const ok = options.bridge.registerFont({
      handle: options.handle,
      familyHint: face.family,
      fontBytes: bytesCopy,
      faceIndex: fontData.faceIndex,
      bold,
      italic,
    });
    if (ok) {
      options.loadedCache?.add(cacheKey);
      registered += 1;
      families.push(face.family);
      if (
        options.registerBrowserFontFace &&
        typeof FontFace !== "undefined" &&
        typeof document !== "undefined" &&
        document.fonts
      ) {
        try {
          const browserFace = new FontFace(face.family, bytesCopy, {
            weight: face.weight ? String(face.weight) : "400",
            style: face.style ?? "normal",
          });
          const loaded = await browserFace.load();
          document.fonts.add(loaded);
        } catch {
          // Best-effort browser FontFace registration; WASM already received the bytes.
        }
      }
    } else {
      skipped += 1;
    }
  }

  return {
    revision: snapshot.revision,
    registered,
    skipped,
    families,
  };
}
