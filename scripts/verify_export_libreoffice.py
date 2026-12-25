#!/usr/bin/env python3
"""Corpus Roundtrip Export-Reopen & Headless LibreOffice Open Verification.

Verifies across diverse upstream corpus decks plus built-in `init-sample`:
  1. `pptx5_cli roundtrip` re-serializes the deck cleanly.
  2. `pptx5_cli validate` passes on the saved `.pptx`.
  3. `pptx5_cli render-diff --threshold 0.05` confirms original vs reopened slide 0 pixel parity.
  4. `soffice --headless --convert-to pdf` opens the saved `.pptx` with exit code 0,
     produces a non-empty PDF, and emits the exact expected visible slide count.
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from typing import List, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]

DEFAULT_CORPUS_DECKS: List[str] = [
    "tests/fixtures/upstream_samples/PPTX2HTML/text.pptx",
    "tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx",
    "tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx",
    "tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx",
    "tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx",
    "tests/fixtures/upstream_samples/python-pptx/dml-fill.pptx",
    "tests/fixtures/upstream_samples/python-pptx/dml-line.pptx",
    "tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx",
    "tests/fixtures/upstream_samples/python-pptx/cht-charts.pptx",
    "tests/fixtures/upstream_samples/python-pptx/shp-groupshape.pptx",
    "tests/fixtures/upstream_samples/python-pptx/shp-picture.pptx",
    "tests/fixtures/upstream_samples/python-pptx/txt-text.pptx",
    "tests/fixtures/upstream_samples/apache-poi/line-chart.pptx",
    "tests/fixtures/upstream_samples/apache-poi/bar-chart.pptx",
    "tests/fixtures/upstream_samples/apache-poi/pie-chart.pptx",
    "tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx",
    "tests/fixtures/upstream_samples/apache-poi/layouts.pptx",
    "tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx",
    "tests/fixtures/upstream_samples/apache-poi/chart-slide-bg.pptx",
    "tests/fixtures/upstream_samples/apache-poi/chart-texture-bg.pptx",
    "tests/fixtures/upstream_samples/apache-poi/bug58144-headers-footers-2007.pptx",
    "tests/fixtures/upstream_samples/apache-poi/highlight-test-case.pptx",
    "tests/fixtures/upstream_samples/apache-tika/testPPT_charts.pptx",
    "tests/fixtures/upstream_samples/apache-tika/testPPT_groups.pptx",
    "tests/fixtures/upstream_samples/apache-tika/testWordArt.pptx",
]


def find_bin(env_var: str, candidates: Tuple[str, ...]) -> str:
    ev = os.environ.get(env_var)
    if ev and shutil.which(ev):
        return ev
    for name in candidates:
        found = shutil.which(name)
        if found:
            return found
        if pathlib.Path(name).is_file():
            return name
    raise RuntimeError(f"Could not find required binary ({candidates[0]})")


def count_visible_slides(pptx_path: pathlib.Path) -> int:
    with zipfile.ZipFile(pptx_path) as zf:
        pres_xml = zf.read("ppt/presentation.xml").decode("utf-8", "ignore")
        rels_xml = zf.read("ppt/_rels/presentation.xml.rels").decode("utf-8", "ignore")
        rel_map = {
            m.group(1): m.group(2)
            for m in re.finditer(r'Id="(rId\d+)"[^>]*Target="([^"]+)"', rels_xml)
        }
        rids = re.findall(r'<p:sldId[^>]*r:id="(rId\d+)"', pres_xml)
        visible = 0
        for rid in rids:
            tgt = rel_map.get(rid, "").lstrip("/")
            part = tgt if tgt.startswith("ppt/") else f"ppt/{tgt}"
            if part in zf.namelist():
                head = zf.read(part)[:2048].decode("utf-8", "ignore")
                if re.search(r'<p:sld\b[^>]*\bshow="0"', head):
                    continue
            visible += 1
        return visible


def count_pdf_pages(pdf_path: pathlib.Path, pdfinfo: str | None) -> int:
    if pdfinfo:
        out = subprocess.check_output([pdfinfo, str(pdf_path)], text=True)
        m = re.search(r"^Pages:\s+(\d+)", out, flags=re.M)
        if m:
            return int(m.group(1))
    raw = pdf_path.read_bytes()
    counts = [int(x) for x in re.findall(rb"/Type\s*/Pages\b[^>]*?/Count\s+(\d+)", raw)]
    if counts:
        return max(counts)
    return len(re.findall(rb"/Type\s*/Page\b(?!s)", raw))


def verify_one_deck(
    idx: int,
    label: str,
    src_path: pathlib.Path,
    cli: pathlib.Path,
    soffice: str,
    pdfinfo: str | None,
    td: pathlib.Path,
    env: dict,
) -> Tuple[str, int, int]:
    work = td / f"deck_{idx}"
    work.mkdir(parents=True, exist_ok=True)
    rt_pptx = work / f"{src_path.stem}_rt.pptx"
    rt_svg = work / "rt.svg"
    orig_png = work / "orig.png"
    rt_png = work / "rt.png"

    subprocess.run(
        [str(cli), "roundtrip", str(src_path), str(rt_pptx), str(rt_svg)],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    subprocess.run(
        [str(cli), "validate", str(rt_pptx)],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    subprocess.run(
        [str(cli), "render", str(src_path), "0", str(orig_png), str(work / "o.svg"), "72"],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    subprocess.run(
        [str(cli), "render", str(rt_pptx), "0", str(rt_png), str(work / "r.svg"), "72"],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    subprocess.run(
        [str(cli), "render-diff", str(orig_png), str(rt_png), "--threshold", "0.05"],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )

    expected_pages = count_visible_slides(rt_pptx)
    profile_dir = work / "lo_profile"
    pdf_out = work / "pdf"
    pdf_out.mkdir(parents=True, exist_ok=True)
    proc = subprocess.run(
        [
            soffice,
            f"-env:UserInstallation=file://{profile_dir}",
            "--headless",
            "--norestore",
            "--nolockcheck",
            "--convert-to",
            "pdf",
            "--outdir",
            str(pdf_out),
            str(rt_pptx),
        ],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"soffice failed on exported {label} (rc={proc.returncode}): {proc.stderr.strip()}"
        )
    pdfs = list(pdf_out.glob("*.pdf"))
    if not pdfs or pdfs[0].stat().st_size < 512:
        raise RuntimeError(f"soffice did not emit a valid PDF for exported {label}")
    actual_pages = count_pdf_pages(pdfs[0], pdfinfo)
    if actual_pages != expected_pages:
        raise RuntimeError(
            f"PDF page count mismatch on exported {label}: expected {expected_pages}, got {actual_pages}"
        )
    return (label, expected_pages, actual_pages)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Verify pptx5 exported .pptx roundtrip & LibreOffice PDF conversion across corpus"
    )
    parser.add_argument("--cli", required=True, help="Path to pptx5_cli binary")
    parser.add_argument("--jobs", type=int, default=4, help="Parallel workers (default: 4)")
    args = parser.parse_args()

    cli = pathlib.Path(args.cli)
    if not cli.is_file():
        print(f"ERROR: pptx5_cli not found: {cli}", file=sys.stderr)
        return 2

    soffice = find_bin(
        "SOFFICE_BIN",
        ("soffice", "/opt/homebrew/bin/soffice", "/usr/local/bin/soffice", "/usr/bin/soffice"),
    )
    pdfinfo = shutil.which("pdfinfo")

    env = os.environ.copy()
    env.setdefault("PPTX5_FONT_DIR", str(ROOT / "assets/fonts"))

    with tempfile.TemporaryDirectory(prefix="pptx5_export_lo_") as td_s:
        td = pathlib.Path(td_s)
        sample_path = td / "init_sample.pptx"
        subprocess.run(
            [str(cli), "init-sample", "-o", str(sample_path)],
            check=True,
            env=env,
            stdout=subprocess.DEVNULL,
        )
        targets: List[Tuple[str, pathlib.Path]] = [("builtin:init-sample", sample_path)]
        for rel in DEFAULT_CORPUS_DECKS:
            p = ROOT / rel
            if not p.is_file():
                print(f"ERROR: missing corpus fixture: {rel}", file=sys.stderr)
                return 2
            targets.append((rel, p))

        results = []
        with ThreadPoolExecutor(max_workers=max(1, min(args.jobs, len(targets)))) as pool:
            futs = [
                pool.submit(verify_one_deck, i, lbl, p, cli, soffice, pdfinfo, td, env)
                for i, (lbl, p) in enumerate(targets)
            ]
            for fut in futs:
                results.append(fut.result())

    total_slides = sum(r[2] for r in results)
    for lbl, exp, act in results:
        print(f"  OK {lbl:72} slides={act}/{exp}")
    print(f"EXPORT_LIBREOFFICE_VERIFY=PASS decks={len(results)} slides={total_slides}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
