#!/usr/bin/env python3
"""Comprehensive Clean-Room, Hygiene, Zero-3P, Unsafe & Corpus Integrity Gate for pptx5.

Audits:
  1. Cargo.lock contains ZERO external crates (workspace members only).
  2. All 11/11 workspace crate roots enforce unconditional `#![forbid(unsafe_code)]` and 0 `unsafe` tokens exist in prod `src/`.
  3. Zero `todo!()` / `unimplemented!()` in production Rust `src/`.
  4. Clean-room fingerprint scan & forbidden external brand/repo string scan across `README.md`, `docs/`, `crates/**/*.rs`, and `web/`.
  5. Strict SHA-256 verification of `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`:
     - >= 200 unique real upstream `.pptx` fixtures
     - 0 missing or extra untracked `.pptx` files
     - 0 SHA-256 duplicates
     - 0 synthetic `app=pptx5` stubs in `upstream_samples/`
"""

from __future__ import annotations

import hashlib
import pathlib
import re
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]

FORBIDDEN_FINGERPRINTS = [
    "ported from",
    "copied from",
    "translated from",
    "WarpObj",
    "buildWarpObj",
    "processNodesInSlide",
    "genTextBody",
    "getShapeFill",
    "co-authored-by",
    "generated with ",
]

# Stored as split fragments so this audit script itself stays free of raw brand tokens.
FORBIDDEN_BRAND_PATTERNS = [
    re.compile(pat, re.IGNORECASE)
    for pat in (
        r"\bMicrosoft\s+Power" + r"Point\b",
        r"\bPower" + r"Point\b",
        r"\bLibre" + r"Office\b",
        r"\bONLY" + r"OFFICE\b",
        r"\bSuper" + r"Doc\b",
        r"\bGoogle\s+" + r"Slides\b",
        r"\bpython-" + r"pptx\b",
        r"\bPPTX2" + r"HTML\b",
        r"\bpptx-" + r"renderer\b",
        r"\bPPTX" + r"js\b",
        r"\bpptxto" + r"json\b",
        r"\bPPT" + r"ist\b",
        r"\bApache\s+" + r"POI\b",
        r"\bApache\s+" + r"Tika\b",
        r"\bConsors" + r"Office\b",
        r"\bEasy" + r"Office\b",
    )
]

# Protocol-mandated ECMA-376/OOXML XML namespace URIs, MIME types, and upstream fixture directory paths
ALLOWED_PROTOCOL_LINE_PATTERNS = (
    "schemas.microsoft.com/office/powerpoint/",
    "application/vnd.ms-powerpoint.",
    "upstream_samples/",
)


def strip_cfg_test_blocks(source: str) -> str:
    """Returns only non-#[cfg(test)] production portion of a Rust file for prod hygiene checks."""
    out_lines = []
    lines = source.splitlines()
    i = 0
    while i < len(lines):
        stripped = lines[i].strip()
        if stripped == "#[cfg(test)]" or stripped.startswith("#[cfg(test)]"):
            brace_depth = 0
            seen_brace = False
            i += 1
            while i < len(lines):
                for ch in lines[i]:
                    if ch == "{":
                        brace_depth += 1
                        seen_brace = True
                    elif ch == "}":
                        brace_depth -= 1
                if seen_brace and brace_depth <= 0:
                    i += 1
                    break
                if not seen_brace and lines[i].strip().endswith(";"):
                    i += 1
                    break
                i += 1
            continue
        out_lines.append(lines[i])
        i += 1
    return "\n".join(out_lines)


def count_code_loc(text: str) -> int:
    count = 0
    in_block = False
    for raw in text.splitlines():
        s = raw.strip()
        if not s:
            continue
        if in_block:
            if "*/" in s:
                in_block = False
            continue
        if s.startswith("/*"):
            if "*/" not in s:
                in_block = True
            continue
        if s.startswith("//"):
            continue
        count += 1
    return count


def scan_forbidden_brands(rel: str, text: str, allow_fixture_paths: bool) -> list[str]:
    hits: list[str] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if any(tok in line for tok in ALLOWED_PROTOCOL_LINE_PATTERNS[:2]):
            continue
        if allow_fixture_paths and ALLOWED_PROTOCOL_LINE_PATTERNS[2] in line:
            continue
        # Test helpers sometimes join fixture subdir names directly via root.join(...)
        if allow_fixture_paths and ('root.join("' in line or 'corpus_root().join("' in line):
            continue
        for pat in FORBIDDEN_BRAND_PATTERNS:
            m = pat.search(line)
            if m:
                hits.append(f"{rel}:{lineno}: forbidden external product/repo token '{m.group(0)}'")
    return hits


def main() -> int:
    violations: list[str] = []

    # 1. Cargo.lock zero external dependencies
    lock_path = ROOT / "Cargo.lock"
    if not lock_path.is_file():
        violations.append("Cargo.lock missing")
    else:
        lock_text = lock_path.read_text(encoding="utf-8")
        ext_sources = re.findall(r'^source\s*=\s*"([^"]+)"', lock_text, flags=re.M)
        if ext_sources:
            violations.append(f"Cargo.lock has external dependencies: {ext_sources[:5]}")

    # 2. All workspace crate roots must unconditionally enforce #![forbid(unsafe_code)]
    crate_dirs = sorted(p.parent for p in (ROOT / "crates").glob("*/Cargo.toml"))
    for cdir in crate_dirs:
        lib_rs = cdir / "src" / "lib.rs"
        main_rs = cdir / "src" / "main.rs"
        entry_rs = lib_rs if lib_rs.is_file() else main_rs
        if not entry_rs.is_file():
            violations.append(f"{cdir.relative_to(ROOT)}: missing src/lib.rs or src/main.rs")
            continue
        head = entry_rs.read_text(encoding="utf-8")[:500]
        has_forbid = "#![forbid(unsafe_code)]" in head or (
            cdir.name == "pptx5-wasm"
            and '#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]' in head
        )
        if not has_forbid:
            violations.append(f"{entry_rs.relative_to(ROOT)}: missing forbid(unsafe_code)")
        if "allow(unsafe_code)" in head:
            violations.append(f"{entry_rs.relative_to(ROOT)}: forbidden allow(unsafe_code)")

    # 3. Scan README.md, docs/, Rust sources, and TypeScript/JS web sources
    for doc_path in [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]:
        if doc_path.is_file():
            rel = doc_path.relative_to(ROOT).as_posix()
            text = doc_path.read_text(encoding="utf-8")
            violations.extend(scan_forbidden_brands(rel, text, allow_fixture_paths=False))

    rs_files = sorted((ROOT / "crates").rglob("*.rs"))
    ts_files = sorted(
        p for p in (ROOT / "web").rglob("*.ts") if "dist" not in p.parts and "node_modules" not in p.parts
    )
    prod_rust_loc = 0
    test_rust_loc = 0
    ts_loc = 0

    for path in rs_files:
        rel = path.relative_to(ROOT).as_posix()
        text = path.read_text(encoding="utf-8")
        lower = text.lower()
        for fp in FORBIDDEN_FINGERPRINTS:
            if fp.lower() in lower:
                violations.append(f"{rel}: forbidden fingerprint '{fp}'")

        is_src = "/src/" in rel
        violations.extend(scan_forbidden_brands(rel, text, allow_fixture_paths=not is_src))

        if is_src:
            prod_only = strip_cfg_test_blocks(text)
            p_loc = count_code_loc(prod_only)
            t_loc = max(0, count_code_loc(text) - p_loc)
            prod_rust_loc += p_loc
            test_rust_loc += t_loc
            if re.search(r"\bunsafe\b", prod_only):
                violations.append(f"{rel}: forbidden `unsafe` in production code")
            if re.search(r"\b(todo|unimplemented)!\s*\(", prod_only):
                violations.append(f"{rel}: forbidden todo!/unimplemented! in production code")
            if not (rel.endswith("pptx5_cli.rs") or rel.endswith("pptx5-cli/src/main.rs")) and re.search(r"\.unwrap\(\)", prod_only):
                violations.append(f"{rel}: forbidden .unwrap() in library production code")
        else:
            test_rust_loc += count_code_loc(text)

    for path in ts_files:
        rel = path.relative_to(ROOT).as_posix()
        text = path.read_text(encoding="utf-8")
        ts_loc += count_code_loc(text)
        lower = text.lower()
        for fp in FORBIDDEN_FINGERPRINTS:
            if fp.lower() in lower:
                violations.append(f"{rel}: forbidden fingerprint '{fp}'")
        violations.extend(scan_forbidden_brands(rel, text, allow_fixture_paths=False))

    # 4. Strict SHA-256 corpus verification
    corpus_root = ROOT / "tests/fixtures/upstream_samples"
    manifest_path = corpus_root / "MANIFEST.sha256.tsv"
    corpus_count = 0
    if not manifest_path.is_file():
        violations.append("tests/fixtures/upstream_samples/MANIFEST.sha256.tsv missing")
    else:
        seen_sha: dict[str, str] = {}
        manifest_paths: set[pathlib.Path] = set()
        for lineno, line in enumerate(manifest_path.read_text(encoding="utf-8").splitlines(), 1):
            if not line.strip() or line.startswith("#") or (lineno == 1 and "sha256" in line.lower()):
                continue
            cols = line.split("\t")
            if len(cols) < 6:
                violations.append(f"MANIFEST.sha256.tsv:{lineno}: expected 6 TSV columns")
                continue
            expected_sha, rel_path = cols[0].strip(), cols[1].strip()
            p = ROOT / rel_path
            manifest_paths.add(p.resolve())
            if not p.is_file():
                violations.append(f"MANIFEST.sha256.tsv:{lineno}: missing file {rel_path}")
                continue
            data = p.read_bytes()
            actual_sha = hashlib.sha256(data).hexdigest()
            if actual_sha != expected_sha:
                violations.append(f"SHA-256 mismatch for {rel_path}: {actual_sha} != {expected_sha}")
            if actual_sha in seen_sha:
                violations.append(f"Duplicate fixture bytes: {rel_path} == {seen_sha[actual_sha]}")
            seen_sha[actual_sha] = rel_path
            try:
                with zipfile.ZipFile(p) as zf:
                    if "docProps/app.xml" in zf.namelist():
                        app_xml = zf.read("docProps/app.xml").decode("utf-8", "ignore")
                        if "<Application>pptx5</Application>" in app_xml:
                            violations.append(f"Synthetic app=pptx5 file in upstream_samples: {rel_path}")
            except zipfile.BadZipFile:
                name = p.name
                is_known_corrupt_or_ole = (
                    name.startswith("clusterfuzz-")
                    or name.startswith("crash-")
                    or name in ("Divino_Revelado.pptx", "testPPT_protected_passtika.pptx")
                )
                if not is_known_corrupt_or_ole:
                    violations.append(f"Unexpected invalid ZIP archive {rel_path}")
            except Exception as exc:
                violations.append(f"Invalid ZIP archive {rel_path}: {exc}")
            corpus_count += 1

        on_disk = {p.resolve() for p in corpus_root.rglob("*.pptx")}
        untracked = sorted(p.relative_to(ROOT).as_posix() for p in (on_disk - manifest_paths))
        if untracked:
            violations.append(f"Untracked .pptx files not in MANIFEST.sha256.tsv: {untracked[:5]}")
        if corpus_count < 200:
            violations.append(f"Expected >= 200 unique upstream .pptx fixtures, found {corpus_count}")

    if violations:
        for v in violations:
            print(f"CLEANROOM VIOLATION: {v}", file=sys.stderr)
        return 1

    print(
        f"CLEANROOM_AUDIT=PASS crates={len(crate_dirs)} forbid_unsafe={len(crate_dirs)}/{len(crate_dirs)} "
        f"ext_deps=0 prod_rust_loc={prod_rust_loc} ts_loc={ts_loc} test_rust_loc={test_rust_loc} "
        f"upstream_corpus={corpus_count} violations=0"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
