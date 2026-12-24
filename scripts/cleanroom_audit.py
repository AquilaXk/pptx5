#!/usr/bin/env python3
"""Structural clean-room integrity and anti-plagiarism gate for pptx5."""

import pathlib
import re
import sys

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
    "pptxtojson",
    "PptxGenJS",
    "PPTist",
    "pipipi-pikachu",
]

ALLOWED_UNSAFE_FILES = set()


def main() -> int:
    rs_files = sorted((ROOT / "crates").rglob("*.rs"))
    if not rs_files:
        print("FAIL: no rust source files found", file=sys.stderr)
        return 1

    violations = []
    total_lines = 0
    for path in rs_files:
        rel = path.relative_to(ROOT)
        text = path.read_text(encoding="utf-8")
        lines = text.splitlines()
        total_lines += len(lines)

        lower = text.lower()
        for fp in FORBIDDEN_FINGERPRINTS:
            if fp.lower() in lower:
                violations.append(f"{rel}: forbidden reference fingerprint '{fp}'")

        if re.search(r"\bunsafe\b", text) and rel not in ALLOWED_UNSAFE_FILES:
            violations.append(f"{rel}: unapproved unsafe block outside libz FFI boundary")

    if violations:
        for v in violations:
            print(f"CLEANROOM VIOLATION: {v}", file=sys.stderr)
        return 1

    print(
        f"CLEANROOM_AUDIT=PASS files={len(rs_files)} lines={total_lines} "
        f"violations=0 unsafe_boundary_only=true"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
