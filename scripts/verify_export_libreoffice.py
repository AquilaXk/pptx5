#!/usr/bin/env python3
"""Corpus Roundtrip + Post-Edit Export-Reopen & Headless LibreOffice Verification.

Verifies across diverse upstream corpus decks plus built-in `init-sample`:
  1. Unmodified roundtrip (`pptx5_cli roundtrip` -> `validate` -> `render-diff --threshold 0.05`
     -> `soffice --headless --convert-to pdf` exact visible slide count).
  2. Visual parity of LibreOffice-reopened exports (`pdftoppm -png -r 72` comparing original
     vs reopened `.pptx` via SSIM + ±1px Ink IoU on representative corpus decks).
  3. Post-edit export roundtrip (`pptx5_cli edit-roundtrip`: edit text, move shape, modify
     fill/style, add new shape on slide 0, add new slide with text -> `validate` -> `soffice`
     PDF conversion -> exact `orig + 1` slide count -> `pdftotext` confirms BOTH preserved
     original text AND newly edited/added shape & slide text appear in LibreOffice's PDF).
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
from typing import Dict, List, Optional, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from visual_parity_slides import compare_rgb_images, decode_png_rgb  # noqa: E402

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

# Representative decks verified for LibreOffice visual similarity (original vs reopened PDF PNGs).
VISUAL_REOPEN_DECKS = {
    "builtin:init-sample",
    "tests/fixtures/upstream_samples/PPTX2HTML/text.pptx",
    "tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx",
    "tests/fixtures/upstream_samples/python-pptx/dml-fill.pptx",
    "tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx",
    "tests/fixtures/upstream_samples/apache-poi/line-chart.pptx",
    "tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx",
    "tests/fixtures/upstream_samples/apache-poi/layouts.pptx",
}

# Decks verified with real post-edit exports (edit text + move + fill + add shape + add slide)
# plus expected preserved text token from original deck to confirm non-destructive persistence.
POST_EDIT_CASES: List[Tuple[str, str]] = [
    ("builtin:init-sample", "pptx5"),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", "Character formatting"),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", "Preset geometries"),
    ("tests/fixtures/upstream_samples/python-pptx/txt-text.pptx", "Foo Bar"),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", "Centered Title"),
    ("tests/fixtures/upstream_samples/apache-poi/bug58144-headers-footers-2007.pptx", "Test file"),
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
        rids = re.findall(r'<[a-zA-Z0-9_]+:sldId[^>]*[a-zA-Z0-9_]+:id="(rId\d+)"', pres_xml)
        visible = 0
        for rid in rids:
            tgt = rel_map.get(rid, "").lstrip("/")
            part = tgt if tgt.startswith("ppt/") else f"ppt/{tgt}"
            if part in zf.namelist():
                head = zf.read(part)[:2048].decode("utf-8", "ignore")
                if re.search(r'<[a-zA-Z0-9_]+:sld\b[^>]*\bshow="0"', head):
                    continue
            visible += 1
        return visible


def count_pdf_pages(pdf_path: pathlib.Path, pdfinfo: Optional[str]) -> int:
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


def convert_pptx_to_pdf(soffice: str, src: pathlib.Path, out_dir: pathlib.Path, profile_dir: pathlib.Path) -> pathlib.Path:
    out_dir.mkdir(parents=True, exist_ok=True)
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
            str(out_dir),
            str(src),
        ],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"soffice failed on {src.name} (rc={proc.returncode}): {proc.stderr.strip()}"
        )
    pdfs = list(out_dir.glob("*.pdf"))
    if not pdfs or pdfs[0].stat().st_size < 512:
        raise RuntimeError(f"soffice did not emit a valid PDF for {src.name}")
    return pdfs[0]


def render_pdf_first_page_png(pdftoppm: str, pdf_path: pathlib.Path, out_prefix: pathlib.Path) -> pathlib.Path:
    subprocess.run(
        [pdftoppm, "-png", "-r", "72", "-f", "1", "-l", "1", str(pdf_path), str(out_prefix)],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    pngs = sorted(out_prefix.parent.glob(f"{out_prefix.name}-*.png"))
    if not pngs:
        raise RuntimeError(f"pdftoppm emitted no PNG for {pdf_path}")
    return pngs[0]


def verify_one_deck(
    idx: int,
    label: str,
    src_path: pathlib.Path,
    cli: pathlib.Path,
    soffice: str,
    pdfinfo: Optional[str],
    pdftoppm: str,
    td: pathlib.Path,
    env: dict,
) -> Tuple[str, int, int, Optional[float], Optional[float]]:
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
    rt_pdf = convert_pptx_to_pdf(soffice, rt_pptx, work / "pdf_rt", work / "lo_profile_rt")
    actual_pages = count_pdf_pages(rt_pdf, pdfinfo)
    if actual_pages != expected_pages:
        raise RuntimeError(
            f"PDF page count mismatch on exported {label}: expected {expected_pages}, got {actual_pages}"
        )

    lo_ssim: Optional[float] = None
    lo_iou: Optional[float] = None
    if label in VISUAL_REOPEN_DECKS:
        orig_pdf = convert_pptx_to_pdf(soffice, src_path, work / "pdf_orig", work / "lo_profile_orig")
        orig_lo_png = render_pdf_first_page_png(pdftoppm, orig_pdf, work / "lo_orig")
        rt_lo_png = render_pdf_first_page_png(pdftoppm, rt_pdf, work / "lo_rt")
        rw, rh, r_rgb = decode_png_rgb(orig_lo_png)
        ow, oh, o_rgb = decode_png_rgb(rt_lo_png)
        metrics = compare_rgb_images(rw, rh, r_rgb, ow, oh, o_rgb)
        lo_ssim = float(metrics["ssim"])
        lo_iou = float(metrics["ink_iou_pm1_pct"])
        if lo_ssim < 0.98 or lo_iou < 95.0:
            raise RuntimeError(
                f"LO reopened visual parity regression on {label}: ssim={lo_ssim:.4f} (<0.98) or ink_iou_pm1={lo_iou:.2f}% (<95.0%)"
            )

    return (label, expected_pages, actual_pages, lo_ssim, lo_iou)


def verify_post_edit_deck(
    idx: int,
    label: str,
    src_path: pathlib.Path,
    preserved_token: str,
    cli: pathlib.Path,
    soffice: str,
    pdfinfo: Optional[str],
    pdftotext: str,
    td: pathlib.Path,
    env: dict,
) -> Tuple[str, int, int, str]:
    work = td / f"post_edit_{idx}"
    work.mkdir(parents=True, exist_ok=True)
    marker = f"R3EDIT{idx}"
    edited_pptx = work / f"{src_path.stem}_edited.pptx"
    orig_visible = count_visible_slides(src_path)

    subprocess.run(
        [str(cli), "edit-roundtrip", str(src_path), str(edited_pptx), marker],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    subprocess.run(
        [str(cli), "validate", str(edited_pptx)],
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )

    expected_pages = orig_visible + 1
    edited_pdf = convert_pptx_to_pdf(soffice, edited_pptx, work / "pdf", work / "lo_profile")
    actual_pages = count_pdf_pages(edited_pdf, pdfinfo)
    if actual_pages != expected_pages:
        raise RuntimeError(
            f"Post-edit PDF page count mismatch on {label}: expected {expected_pages} (orig {orig_visible} + 1), got {actual_pages}"
        )

    pdf_text = subprocess.check_output([pdftotext, str(edited_pdf), "-"], text=True)
    pdf_compact = re.sub(r"\s+", "", pdf_text)
    required_tokens = [
        preserved_token,
        f"{marker}_EDITED",
        f"{marker}_ADDED_SHAPE",
        f"{marker}_ADDED_SLIDE",
    ]
    missing = [tok for tok in required_tokens if re.sub(r"\s+", "", tok) not in pdf_compact]
    if missing:
        raise RuntimeError(
            f"Post-edit pdftotext missing expected tokens on {label}: {missing} (extracted len={len(pdf_text)})"
        )
    return (label, expected_pages, actual_pages, marker)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Verify pptx5 exported .pptx roundtrip, post-edit persistence, and LibreOffice visual parity"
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
    pdftoppm = find_bin(
        "PDFTOPPM_BIN",
        ("pdftoppm", "/opt/homebrew/bin/pdftoppm", "/usr/local/bin/pdftoppm", "/usr/bin/pdftoppm"),
    )
    pdftotext = find_bin(
        "PDFTOTEXT_BIN",
        ("pdftotext", "/opt/homebrew/bin/pdftotext", "/usr/local/bin/pdftotext", "/usr/bin/pdftotext"),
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
        path_map: Dict[str, pathlib.Path] = {"builtin:init-sample": sample_path}
        targets: List[Tuple[str, pathlib.Path]] = [("builtin:init-sample", sample_path)]
        for rel in DEFAULT_CORPUS_DECKS:
            p = ROOT / rel
            if not p.is_file():
                print(f"ERROR: missing corpus fixture: {rel}", file=sys.stderr)
                return 2
            path_map[rel] = p
            targets.append((rel, p))

        results = []
        edit_results = []
        with ThreadPoolExecutor(max_workers=max(1, min(args.jobs, len(targets)))) as pool:
            futs = [
                pool.submit(verify_one_deck, i, lbl, p, cli, soffice, pdfinfo, pdftoppm, td, env)
                for i, (lbl, p) in enumerate(targets)
            ]
            edit_futs = [
                pool.submit(
                    verify_post_edit_deck,
                    i,
                    lbl,
                    path_map[lbl],
                    preserved_tok,
                    cli,
                    soffice,
                    pdfinfo,
                    pdftotext,
                    td,
                    env,
                )
                for i, (lbl, preserved_tok) in enumerate(POST_EDIT_CASES)
            ]
            for fut in futs:
                results.append(fut.result())
            for fut in edit_futs:
                edit_results.append(fut.result())

    total_slides = sum(r[2] for r in results)
    visual_checked = 0
    for lbl, exp, act, ssim, iou in results:
        if ssim is not None and iou is not None:
            visual_checked += 1
            print(f"  OK {lbl:68} slides={act}/{exp} lo_ssim={ssim:.4f} lo_iou={iou:.2f}%")
        else:
            print(f"  OK {lbl:68} slides={act}/{exp}")
    print("--- Post-Edit Export Roundtrip + LibreOffice PDF Text & Slide Count ---")
    for lbl, exp, act, marker in edit_results:
        print(f"  OK [POST-EDIT] {lbl:56} slides={act}/{exp} marker={marker} text=VERIFIED")
    print(
        f"EXPORT_LIBREOFFICE_VERIFY=PASS decks={len(results)} slides={total_slides} "
        f"lo_visual_checked={visual_checked} post_edit_decks={len(edit_results)}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
