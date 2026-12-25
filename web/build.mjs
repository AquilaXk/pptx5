#!/usr/bin/env node
/**
 * Zero-dependency ESM + TypeScript declaration + WASM + PROVENANCE.json build pipeline for `web/`.
 *
 * Uses Node's built-in `module.stripTypeScriptTypes` to emit clean ESM `.js` files into `web/dist/`
 * (rewriting extensionless relative imports to `.js`), emits matching `.d.ts` declarations, syncs
 * the freshly compiled `pptx5_wasm.wasm` binary into `web/dist/pptx5_wasm.wasm` and
 * `web/pptx5_wasm.wasm`, and generates Fail-Closed `web/PROVENANCE.json`.
 */

import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_DIR = __dirname;
const ROOT_DIR = path.resolve(WEB_DIR, "..");
const DIST_DIR = path.join(WEB_DIR, "dist");

const TS_SOURCES = [
  "index.ts",
  "pptx5-bridge.ts",
  "pptx5-sdk.ts",
  "pptx5-editor.ts",
  "renderers.ts",
  "embed/host-fonts.ts",
  "embed/protocol.ts",
  "adapters/react.ts",
  "adapters/vue.ts",
  "adapters/custom-element.ts",
];

function sha256Hex(buf) {
  return crypto.createHash("sha256").update(buf).digest("hex");
}

function rewriteRelativeImportsToJs(code) {
  return code
    .replace(
      /(from\s+["'])(\.\.?\/[^"']+?)(["'])/g,
      (_m, p1, spec, p3) =>
        spec.endsWith(".js") || spec.endsWith(".mjs") || spec.endsWith(".json")
          ? `${p1}${spec}${p3}`
          : `${p1}${spec}.js${p3}`,
    )
    .replace(
      /(import\s*\(\s*["'])(\.\.?\/[^"']+?)(["']\s*\))/g,
      (_m, p1, spec, p3) =>
        spec.endsWith(".js") || spec.endsWith(".mjs")
          ? `${p1}${spec}${p3}`
          : `${p1}${spec}.js${p3}`,
    );
}

/**
 * Generates clean `.d.ts` ambient declaration files directly from the strict TypeScript source
 * so zero external `tsc` dependency is needed in offline/clean-room environments.
 */
function emitDeclarationFromTs(tsSource) {
  const rewritten = rewriteRelativeImportsToJs(tsSource);
  // Preserve all exported types, interfaces, type aliases, const declarations, and class/function signatures
  const lines = rewritten.split(/\r?\n/);
  const out = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    // Keep export * and import type / import lines
    if (
      trimmed.startsWith("export * from ") ||
      trimmed.startsWith("import ") ||
      trimmed.startsWith("export type ") ||
      trimmed.startsWith("export interface ")
    ) {
      out.push(line);
      if (trimmed.startsWith("export interface ") || (trimmed.startsWith("export type ") && !trimmed.endsWith(";"))) {
        let depth = (line.match(/\{/g) || []).length - (line.match(/\}/g) || []).length;
        while (i + 1 < lines.length && (depth > 0 || (trimmed.startsWith("export type ") && !lines[i].trim().endsWith(";")))) {
          i += 1;
          out.push(lines[i]);
          depth += (lines[i].match(/\{/g) || []).length - (lines[i].match(/\}/g) || []).length;
          if (depth <= 0 && (lines[i].trim().endsWith(";") || lines[i].trim() === "}")) {
            break;
          }
        }
      }
      i += 1;
      continue;
    }

    // Exported const declaration
    const constMatch = line.match(/^export const (\w+)\s*(?::\s*([^=]+))?=/);
    if (constMatch) {
      const [, name, typeAnn] = constMatch;
      out.push(`export declare const ${name}: ${typeAnn ? typeAnn.trim() : "unknown"};`);
      i += 1;
      continue;
    }

    // Exported function declaration
    const fnMatch = line.match(/^export (async )?function (\w+)/);
    if (fnMatch) {
      let sig = line;
      while (i + 1 < lines.length && !sig.includes("{")) {
        i += 1;
        sig += "\n" + lines[i];
      }
      const braceIdx = sig.indexOf("{");
      if (braceIdx !== -1) {
        const header = sig.slice(0, braceIdx).trim().replace(/^export (?:async )?function /, "export declare function ");
        out.push(`${header};`);
      }
      i += 1;
      continue;
    }

    // Exported class declaration
    const clsMatch = line.match(/^export class (\w+)([^{]*)\{/);
    if (clsMatch) {
      out.push(`export declare class ${clsMatch[1]}${clsMatch[2]}{`);
      let depth = 1;
      i += 1;
      while (i < lines.length && depth > 0) {
        const cl = lines[i];
        const ct = cl.trim();
        if (depth === 1 && (ct.startsWith("public ") || ct.startsWith("static ") || ct.startsWith("readonly "))) {
          if (ct.includes("(")) {
            let sig = cl;
            while (i + 1 < lines.length && !sig.includes("{") && !sig.trim().endsWith(";")) {
              i += 1;
              sig += "\n" + lines[i];
            }
            const bi = sig.indexOf("{");
            if (bi !== -1) {
              out.push(`${sig.slice(0, bi).trimEnd().replace(/\basync\s+/, "")};`);
              let md = (sig.slice(bi).match(/\{/g) || []).length - (sig.slice(bi).match(/\}/g) || []).length;
              while (i + 1 < lines.length && md > 0) {
                i += 1;
                md += (lines[i].match(/\{/g) || []).length - (lines[i].match(/\}/g) || []).length;
              }
            } else {
              out.push(sig);
            }
            i += 1;
            continue;
          } else {
            const eq = cl.indexOf("=");
            const decl = eq !== -1 ? `${cl.slice(0, eq).trimEnd()};` : cl;
            out.push(decl);
          }
        }
        depth += (cl.match(/\{/g) || []).length - (cl.match(/\}/g) || []).length;
        i += 1;
      }
      out.push("}");
      continue;
    }

    i += 1;
  }
  return out.join("\n") + "\n";
}

function getGitCommit() {
  try {
    return execFileSync("git", ["rev-parse", "HEAD"], { cwd: ROOT_DIR, encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function getRustToolchain() {
  try {
    return execFileSync("rustc", ["--version"], { cwd: ROOT_DIR, encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function main() {
  const compileWasm = process.argv.includes("--compile-wasm");
  const noProvenance = process.argv.includes("--no-provenance");
  const canonicalRustflags =
    "--remap-path-prefix=$WORKSPACE=/pptx5 --remap-path-prefix=$HOME=/home";
  const buildCommand =
    `CARGO_BUILD_JOBS=2 RUSTFLAGS="${canonicalRustflags}" cargo build -p pptx5-wasm --target wasm32-unknown-unknown --release --locked`;

  if (compileWasm) {
    const actualRustflags = [
      process.env.RUSTFLAGS ?? "",
      `--remap-path-prefix=${ROOT_DIR}=/pptx5`,
      `--remap-path-prefix=${os.homedir()}=/home`,
    ]
      .filter(Boolean)
      .join(" ");
    execFileSync(
      "cargo",
      ["build", "-p", "pptx5-wasm", "--target", "wasm32-unknown-unknown", "--release", "--locked"],
      {
        cwd: ROOT_DIR,
        stdio: "inherit",
        env: {
          ...process.env,
          CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? "2",
          RUSTFLAGS: actualRustflags,
        },
      },
    );
  }

  // Sync root LICENSE into web/LICENSE so the published npm tarball always ships LICENSE
  const rootLicense = path.join(ROOT_DIR, "LICENSE");
  const webLicense = path.join(WEB_DIR, "LICENSE");
  if (fs.existsSync(rootLicense)) {
    fs.copyFileSync(rootLicense, webLicense);
  }

  fs.mkdirSync(DIST_DIR, { recursive: true });
  const artifacts = [];

  for (const relTs of TS_SOURCES) {
    const srcPath = path.join(WEB_DIR, relTs);
    const tsCode = fs.readFileSync(srcPath, "utf8");
    const stripped = stripTypeScriptTypes(tsCode, { mode: "strip" });
    const jsCode = rewriteRelativeImportsToJs(stripped);

    const relJs = relTs.replace(/\.ts$/, ".js");
    const outJsPath = path.join(DIST_DIR, relJs);
    fs.mkdirSync(path.dirname(outJsPath), { recursive: true });
    fs.writeFileSync(outJsPath, jsCode, "utf8");

    const relDts = relTs.replace(/\.ts$/, ".d.ts");
    const outDtsPath = path.join(DIST_DIR, relDts);
    const dtsCode = emitDeclarationFromTs(tsCode);
    fs.writeFileSync(outDtsPath, dtsCode, "utf8");

    const jsBuf = fs.readFileSync(outJsPath);
    const dtsBuf = fs.readFileSync(outDtsPath);
    artifacts.push({
      path: `dist/${relJs}`,
      bytes: jsBuf.byteLength,
      sha256: sha256Hex(jsBuf),
    });
    artifacts.push({
      path: `dist/${relDts}`,
      bytes: dtsBuf.byteLength,
      sha256: sha256Hex(dtsBuf),
    });
  }

  // Sync fresh wasm32 binary into web/dist/pptx5_wasm.wasm AND web/pptx5_wasm.wasm
  const targetWasm = path.join(
    ROOT_DIR,
    "target",
    "wasm32-unknown-unknown",
    "release",
    "pptx5_wasm.wasm",
  );
  const distWasm = path.join(DIST_DIR, "pptx5_wasm.wasm");
  const legacyWasm = path.join(WEB_DIR, "pptx5_wasm.wasm");

  if (fs.existsSync(targetWasm)) {
    fs.copyFileSync(targetWasm, distWasm);
    fs.copyFileSync(targetWasm, legacyWasm);
  } else if (fs.existsSync(legacyWasm)) {
    fs.copyFileSync(legacyWasm, distWasm);
  } else {
    throw new Error(`No compiled pptx5_wasm.wasm found at ${targetWasm} or ${legacyWasm}`);
  }

  const wasmBuf = fs.readFileSync(distWasm);
  const wasmSha = sha256Hex(wasmBuf);
  artifacts.push({
    path: "dist/pptx5_wasm.wasm",
    bytes: wasmBuf.byteLength,
    sha256: wasmSha,
  });

  // Record tarball-shipped runtime assets and LICENSE (never unshipped paths)
  for (const extraRel of ["LICENSE", "index.html", "studio.css", "studio.js", "dev-server.mjs"]) {
    const extraPath = path.join(WEB_DIR, extraRel);
    if (fs.existsSync(extraPath)) {
      const buf = fs.readFileSync(extraPath);
      artifacts.push({
        path: extraRel,
        bytes: buf.byteLength,
        sha256: sha256Hex(buf),
      });
    }
  }

  // Verify WASM export count directly during build (Fail-Closed)
  const mod = new WebAssembly.Module(wasmBuf);
  const exports = WebAssembly.Module.exports(mod).map((e) => e.name);
  const requiredDx = [
    "pptx5_wasm_inspect_json",
    "pptx5_wasm_validate",
    "pptx5_wasm_explain_cost_plan",
    "pptx5_wasm_export_markdown",
    "pptx5_wasm_export_storyboard_json",
    "pptx5_wasm_audit_accessibility",
    "pptx5_wasm_bm25_search_staged",
    "pptx5_wasm_read_paragraphs_json",
    "pptx5_wasm_apply_copilot_edits_staged",
    "pptx5_export_pdf",
    "pptx5_verify_bytes_staged",
    "pptx5_register_font_staged",
  ];
  const missing = requiredDx.filter((name) => !exports.includes(name));
  if (missing.length > 0) {
    throw new Error(
      `STALE WASM BINARY DETECTED: missing required exports: ${missing.join(", ")} (run build:wasm)`,
    );
  }

  const pkg = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "package.json"), "utf8"));
  const provenance = {
    schemaVersion: 1,
    package: pkg.name,
    version: pkg.version,
    commit: getGitCommit(),
    rustToolchain: getRustToolchain(),
    nodeVersion: process.version,
    rustflags: canonicalRustflags,
    buildCommand,
    wasmTarget: "wasm32-unknown-unknown",
    wasmExportCount: exports.length,
    artifacts,
  };
  if (!noProvenance) {
    fs.writeFileSync(
      path.join(WEB_DIR, "PROVENANCE.json"),
      JSON.stringify(provenance, null, 2) + "\n",
      "utf8",
    );
  }
  process.stdout.write(
    `WEB_BUILD=PASS version=${pkg.version} esm_modules=${TS_SOURCES.length} wasm_bytes=${wasmBuf.byteLength} wasm_exports=${exports.length} provenance=${noProvenance ? "preserved" : "written"} sha256=${wasmSha.slice(0, 16)}...\n`,
  );
}

main();
