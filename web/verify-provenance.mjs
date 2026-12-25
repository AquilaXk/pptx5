#!/usr/bin/env node
/**
 * Fail-Closed Provenance & SHA-256 Integrity Verifier for `@consorsoffice/pptx5-wasm`.
 */

import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PROVENANCE_PATH = path.join(__dirname, "PROVENANCE.json");

function main() {
  if (!fs.existsSync(PROVENANCE_PATH)) {
    throw new Error(`Missing PROVENANCE.json at ${PROVENANCE_PATH}`);
  }
  const rawProvText = fs.readFileSync(PROVENANCE_PATH, "utf8");
  const prov = JSON.parse(rawProvText);
  if (prov.schemaVersion !== 1) {
    throw new Error(`Unsupported PROVENANCE schemaVersion: ${String(prov.schemaVersion)}`);
  }
  if (typeof prov.rustflags !== "string" || !prov.rustflags.includes("--remap-path-prefix")) {
    throw new Error("PROVENANCE.json must declare rustflags with --remap-path-prefix");
  }
  if (/\/Users\/|\/Volumes\/|\/home\/runner\/|C:\\\\Users\\\\/i.test(rawProvText)) {
    throw new Error("PROVENANCE.json must not leak host filesystem paths");
  }
  if (!Array.isArray(prov.artifacts) || prov.artifacts.length < 4) {
    throw new Error("PROVENANCE.json must list compiled ESM, .d.ts, and .wasm artifacts");
  }

  let verified = 0;
  let wasmBytes = 0;
  let wasmSha = "";

  for (const item of prov.artifacts) {
    if (
      typeof item.path !== "string" ||
      typeof item.bytes !== "number" ||
      typeof item.sha256 !== "string" ||
      !/^[0-9a-f]{64}$/.test(item.sha256)
    ) {
      throw new Error(`Invalid artifact record in PROVENANCE.json: ${JSON.stringify(item)}`);
    }
    const fullPath = path.join(__dirname, item.path);
    if (!fs.existsSync(fullPath)) {
      throw new Error(`Missing artifact listed in PROVENANCE.json: ${item.path}`);
    }
    const raw = fs.readFileSync(fullPath);
    if (raw.byteLength !== item.bytes) {
      throw new Error(
        `Byte length mismatch for ${item.path}: expected ${item.bytes}, actual ${raw.byteLength}`,
      );
    }
    const actualSha = crypto.createHash("sha256").update(raw).digest("hex");
    if (actualSha !== item.sha256) {
      throw new Error(
        `SHA-256 mismatch for ${item.path}: expected ${item.sha256}, actual ${actualSha}`,
      );
    }
    if (item.path === "dist/pptx5_wasm.wasm") {
      wasmBytes = raw.byteLength;
      wasmSha = actualSha;
      const mod = new WebAssembly.Module(raw);
      const exportCount = WebAssembly.Module.exports(mod).length;
      if (exportCount !== prov.wasmExportCount) {
        throw new Error(
          `WASM export count drift: PROVENANCE=${prov.wasmExportCount}, binary=${exportCount}`,
        );
      }
    }
    verified += 1;
  }

  if (wasmBytes === 0) {
    throw new Error("PROVENANCE.json missing required dist/pptx5_wasm.wasm entry");
  }

  // Ensure web/pptx5_wasm.wasm is byte-identical to web/dist/pptx5_wasm.wasm (zero stale binary)
  const legacyPath = path.join(__dirname, "pptx5_wasm.wasm");
  if (fs.existsSync(legacyPath)) {
    const legacySha = crypto.createHash("sha256").update(fs.readFileSync(legacyPath)).digest("hex");
    if (legacySha !== wasmSha) {
      throw new Error("STALE web/pptx5_wasm.wasm differs from web/dist/pptx5_wasm.wasm");
    }
  }

  process.stdout.write(
    `PROVENANCE_VERIFY=PASS schema=1 version=${prov.version} artifacts=${verified} wasm_bytes=${wasmBytes} exports=${prov.wasmExportCount} sha256=${wasmSha.slice(0, 16)}...\n`,
  );
}

try {
  main();
} catch (err) {
  process.stderr.write(`PROVENANCE_VERIFY=FAIL ${err instanceof Error ? err.message : String(err)}\n`);
  process.exit(1);
}
