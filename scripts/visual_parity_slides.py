#!/usr/bin/env python3
"""Genuine Zero-Dependency Visual & Pixel Parity Verifier against Headless Reference Renderer.

Compares live `pptx5_cli render` 96 DPI RGBA PNG output directly against the headless
reference renderer (`soffice --headless --convert-to pdf` + `pdftoppm -png -r 96`)
using only the Python 3 standard library (no external imaging or presentation packages).

Reports BOTH whole-slide AND foreground-only (non-white-margin) metrics:
  - exact_0lsb_pct : exact RGB byte-for-byte match
  - within4_pct    : max |dR,dG,dB| <= 4
  - within16_pct   : max |dR,dG,dB| <= 16
  - fg_within16_pct: within16 computed strictly over union of non-white foreground pixels
  - fg_exact_pct   : exact 0-LSB over foreground pixels
  - mae            : Mean Absolute Error across RGB channels (0..255)
  - fg_mae         : MAE restricted to foreground pixels
  - ssim           : Global luminance SSIM (0.0..1.0)
"""

from __future__ import annotations

import argparse
import array
from concurrent.futures import ThreadPoolExecutor
import json
import math
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile
import zlib
from typing import Dict, List, Optional, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]

# Slides where the headless reference converter omits Traditional Chinese glyphs
# completely (rendering a blank slide except footer date/page) while pptx5 renders them.
# Reported transparently in every run and excluded from strict per-slide oracle-mismatch
# collapse checks only when `--exclude-known-oracle-cjk-drops` is enabled.
ORACLE_KNOWN_CJK_DROP_SLIDES = {
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 0),
    ("tests/fixtures/upstream_samples/pptxtojson_ghpages/test.pptx", 0),
}

DEFAULT_BENCHMARK_SLIDES: List[Tuple[str, int]] = [
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 1),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 1),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 16),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 1),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 8),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 17),
    ("tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/dml-fill.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/dml-line.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-charts.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-autoshape-adjustments.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/font-color.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-connector-props.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-freeform.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-groupshape.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-picture.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/sld-background.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/txt-text.pptx", 0),
    ("tests/fixtures/upstream_samples/pptx-renderer/docs__example__embedded-font__source.pptx", 0),
    ("tests/fixtures/upstream_samples/pptx-renderer/docs__example__table-stale-frame__source.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/bar-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/line-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/pie-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/WithMaster.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/WithMaster.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/54542_cropped_bitmap.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/SampleShow.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/SampleShow.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/bug58144-headers-footers-2007.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug60993.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug68703.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/chart-picture-bg.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/chart-slide-bg.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/chart-texture-bg.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/crop-to-0.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/highlight-test-case.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/minimal-gradient-fill-issue.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/picture-transparency.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/placeholder-layout-color.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_charts.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_groups.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_masterFooter.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testWordArt.pptx", 0),
    ("tests/fixtures/upstream_samples/pptxtojson_ghpages/test.pptx", 0),
    ("tests/fixtures/upstream_samples/pptxtojson_ghpages/test.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 6),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 9),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 10),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 11),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 12),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 6),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 8),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 10),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 11),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 13),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 15),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 17),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 6),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 8),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 11),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 12),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 13),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 14),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 16),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 1),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 6),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 8),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 9),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 10),
    ("tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 11),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 3),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 6),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Footer.pptx", 10),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Header.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/45541_Header.pptx", 10),
    ("tests/fixtures/upstream_samples/apache-poi/45545_Comment.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/45545_Comment.pptx", 10),
    ("tests/fixtures/upstream_samples/apache-poi/49386-null_dates.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/51187.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/56812.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/63200.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/ArtisticEffectSample.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/ArtisticEffectSample.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/EmbeddedVideo.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/KEY02.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/LIBRE_OFFICE-100610-0.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/LIBRE_OFFICE-100610-0.pptx", 8),
    ("tests/fixtures/upstream_samples/apache-poi/LIBRE_OFFICE-100610-0.pptx", 16),
    ("tests/fixtures/upstream_samples/apache-poi/OverlappingRelations.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/OverlappingRelations.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/OverlappingRelations.pptx", 3),
    ("tests/fixtures/upstream_samples/apache-poi/aascu.org_hbcu_leadershipsummit_cooper_.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/aascu.org_hbcu_leadershipsummit_cooper_.pptx", 8),
    ("tests/fixtures/upstream_samples/apache-poi/aascu.org_hbcu_leadershipsummit_cooper_.pptx", 15),
    ("tests/fixtures/upstream_samples/apache-poi/ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx", 7),
    ("tests/fixtures/upstream_samples/apache-poi/aptia.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/aptia.pptx", 4),
    ("tests/fixtures/upstream_samples/apache-poi/aptia.pptx", 8),
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 3),
    ("tests/fixtures/upstream_samples/apache-poi/bug60499.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug62513.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug62513.pptx", 9),
    ("tests/fixtures/upstream_samples/apache-poi/bug62736.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug63290.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug65228.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug65523.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/bug65673.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/copy-slide-demo.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/crop-to-0.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/crop-to-0.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 5),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 7),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 8),
    ("tests/fixtures/upstream_samples/apache-poi/layouts.pptx", 9),
    ("tests/fixtures/upstream_samples/apache-poi/missing-blip-fill.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/picture-transparency.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/picture-transparency.pptx", 3),
    ("tests/fixtures/upstream_samples/apache-poi/pptx2svg.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/prProps.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/present1.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/sample.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/sample.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/sample_pptx_grouping_issues.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/sections-replies-saved-by-powerpoint.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/sections-replies-saved-by-powerpoint.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/sections-replies-saved-by-powerpoint.pptx", 2),
    ("tests/fixtures/upstream_samples/apache-poi/shapes.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/shapes.pptx", 3),
    ("tests/fixtures/upstream_samples/apache-poi/shapes.pptx", 5),
    ("tests/fixtures/upstream_samples/apache-poi/smartart-simple.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/table-with-different-font-colors.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/table-with-different-font-colors.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/table-with-theme.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/table_test.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/test-data__xmldsign__hello-world-signed.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/test-data__xmldsign__hello-world-unsigned.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/test-data__xmldsign__ms-office-2010-signed.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/testPPT.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/testPPT.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/text-highlight.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/themes.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/themes.pptx", 5),
    ("tests/fixtures/upstream_samples/apache-poi/themes.pptx", 9),
    ("tests/fixtures/upstream_samples/apache-poi/tika-2605.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/tika-2605.pptx", 7),
    ("tests/fixtures/upstream_samples/apache-poi/tika-2605.pptx", 13),
    ("tests/fixtures/upstream_samples/apache-tika/testComment.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testOCR.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPTX_Thumbnail.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_2imgs.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_comment.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_custom_props.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_oleWorkbook.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_various2.pptx", 4),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_various2.pptx", 9),
    ("tests/fixtures/upstream_samples/apache-tika/test_embedded_zip.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-tika/test_embedded_zip.pptx", 2),
    ("tests/fixtures/upstream_samples/pptx-renderer/docs__example__image-crop-css-reset__source.pptx", 0),
    ("tests/fixtures/upstream_samples/pptx-renderer/source.pptx", 0),
    ("tests/fixtures/upstream_samples/pptx-renderer/source.pptx", 1),
    ("tests/fixtures/upstream_samples/python-pptx/cht-category-access.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-chart-type.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-datalabels.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-datalabels.pptx", 2),
    ("tests/fixtures/upstream_samples/python-pptx/cht-datalabels.pptx", 4),
    ("tests/fixtures/upstream_samples/python-pptx/cht-legend-props.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-legend-props.pptx", 1),
    ("tests/fixtures/upstream_samples/python-pptx/cht-legend-props.pptx", 2),
]


def find_soffice() -> str:
    env_bin = os.environ.get("SOFFICE_BIN")
    if env_bin and shutil.which(env_bin):
        return env_bin
    for name in (
        "soffice",
        "/opt/homebrew/bin/soffice",
        "/usr/local/bin/soffice",
        "/usr/bin/soffice",
    ):
        found = shutil.which(name)
        if found:
            return found
        if pathlib.Path(name).is_file():
            return name
    raise RuntimeError("Could not find 'soffice' binary in PATH (set SOFFICE_BIN if installed elsewhere)")


def find_pdftoppm() -> str:
    for name in ("pdftoppm", "/opt/homebrew/bin/pdftoppm", "/usr/local/bin/pdftoppm", "/usr/bin/pdftoppm"):
        found = shutil.which(name)
        if found:
            return found
        if pathlib.Path(name).is_file():
            return name
    raise RuntimeError("Could not find 'pdftoppm' binary in PATH")


def find_pptx5_cli(cli_override: Optional[str] = None) -> pathlib.Path:
    if cli_override:
        p = pathlib.Path(cli_override)
        if p.is_file():
            return p
        raise RuntimeError(f"Specified --cli binary not found: {cli_override}")
    for candidate in (
        ROOT / "target/release/pptx5_cli",
        ROOT / "target/debug/pptx5_cli",
    ):
        if candidate.is_file():
            return candidate
    raise RuntimeError(
        "pptx5_cli binary not found; build with `CARGO_BUILD_JOBS=2 cargo build --release --bin pptx5_cli`"
    )


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def decode_png_rgb(path: pathlib.Path) -> Tuple[int, int, bytes]:
    """Pure-stdlib PNG decoder returning (width, height, RGB24 bytes)."""
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"Not a PNG file: {path}")

    pos = 8
    width = height = bit_depth = color_type = interlace = 0
    palette = b""
    idat_chunks: List[bytes] = []

    while pos + 8 <= len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
        elif ctype == b"PLTE":
            palette = chunk
        elif ctype == b"IDAT":
            idat_chunks.append(chunk)
        elif ctype == b"IEND":
            break

    if bit_depth != 8 or interlace != 0:
        raise ValueError(
            f"Unsupported PNG format in {path}: bit_depth={bit_depth} interlace={interlace}"
        )

    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color_type)
    if channels is None:
        raise ValueError(f"Unsupported PNG color_type={color_type} in {path}")

    raw = zlib.decompress(b"".join(idat_chunks))
    stride = width * channels
    bpp = channels
    recon = bytearray(height * stride)

    in_off = 0
    for y in range(height):
        ftype = raw[in_off]
        in_off += 1
        row_start = y * stride
        prev_start = (y - 1) * stride
        if ftype == 0:
            recon[row_start : row_start + stride] = raw[in_off : in_off + stride]
        elif ftype == 1:
            for i in range(stride):
                left = recon[row_start + i - bpp] if i >= bpp else 0
                recon[row_start + i] = (raw[in_off + i] + left) & 0xFF
        elif ftype == 2:
            if y == 0:
                recon[row_start : row_start + stride] = raw[in_off : in_off + stride]
            else:
                for i in range(stride):
                    recon[row_start + i] = (raw[in_off + i] + recon[prev_start + i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = recon[row_start + i - bpp] if i >= bpp else 0
                up = recon[prev_start + i] if y > 0 else 0
                recon[row_start + i] = (raw[in_off + i] + ((left + up) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                left = recon[row_start + i - bpp] if i >= bpp else 0
                up = recon[prev_start + i] if y > 0 else 0
                upleft = recon[prev_start + i - bpp] if (y > 0 and i >= bpp) else 0
                recon[row_start + i] = (raw[in_off + i] + _paeth(left, up, upleft)) & 0xFF
        else:
            raise ValueError(f"Unknown PNG filter type {ftype}")
        in_off += stride

    if color_type == 2:
        return width, height, bytes(recon)

    rgb = bytearray(width * height * 3)
    if color_type == 6:
        # Composite RGBA onto white background (255, 255, 255)
        src = recon
        out_i = 0
        for i in range(0, len(src), 4):
            a = src[i + 3]
            if a == 255:
                rgb[out_i] = src[i]
                rgb[out_i + 1] = src[i + 1]
                rgb[out_i + 2] = src[i + 2]
            elif a == 0:
                rgb[out_i] = 255
                rgb[out_i + 1] = 255
                rgb[out_i + 2] = 255
            else:
                inv = 255 - a
                rgb[out_i] = (src[i] * a + 255 * inv + 127) // 255
                rgb[out_i + 1] = (src[i + 1] * a + 255 * inv + 127) // 255
                rgb[out_i + 2] = (src[i + 2] * a + 255 * inv + 127) // 255
            out_i += 3
    elif color_type == 0:
        out_i = 0
        for v in recon:
            rgb[out_i] = v
            rgb[out_i + 1] = v
            rgb[out_i + 2] = v
            out_i += 3
    elif color_type == 4:
        out_i = 0
        for i in range(0, len(recon), 2):
            v, a = recon[i], recon[i + 1]
            c = (v * a + 255 * (255 - a) + 127) // 255
            rgb[out_i] = c
            rgb[out_i + 1] = c
            rgb[out_i + 2] = c
            out_i += 3
    elif color_type == 3:
        out_i = 0
        for idx in recon:
            po = idx * 3
            rgb[out_i] = palette[po]
            rgb[out_i + 1] = palette[po + 1]
            rgb[out_i + 2] = palette[po + 2]
            out_i += 3
    return width, height, bytes(rgb)


def encode_png_rgb(width: int, height: int, rgb: bytes) -> bytes:
    """Pure-stdlib RGB24 PNG encoder for side-by-side diagnostic images."""
    stride = width * 3
    raw = bytearray((stride + 1) * height)
    for y in range(height):
        raw[y * (stride + 1)] = 0
        src_o = y * stride
        dst_o = y * (stride + 1) + 1
        raw[dst_o : dst_o + stride] = rgb[src_o : src_o + stride]

    def chunk(ctype: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + ctype + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def write_side_by_side_diff(
    out_path: pathlib.Path,
    ref_w: int,
    ref_h: int,
    ref_rgb: bytes,
    our_w: int,
    our_h: int,
    our_rgb: bytes,
) -> None:
    """Writes [Reference Renderer | pptx5 Live | 4x Amplified Diff Heatmap] PNG."""
    w = min(ref_w, our_w)
    h = min(ref_h, our_h)
    gap = 4
    out_w = w * 3 + gap * 2
    out = bytearray(out_w * h * 3)
    # Gray separator fill
    for i in range(0, len(out), 3):
        out[i] = 180
        out[i + 1] = 180
        out[i + 2] = 180

    for y in range(h):
        ro = y * ref_w * 3
        oo = y * our_w * 3
        dst_row = y * out_w * 3
        out[dst_row : dst_row + w * 3] = ref_rgb[ro : ro + w * 3]
        p2 = dst_row + (w + gap) * 3
        out[p2 : p2 + w * 3] = our_rgb[oo : oo + w * 3]
        p3 = dst_row + (w * 2 + gap * 2) * 3
        for x in range(w):
            ri = ro + x * 3
            oi = oo + x * 3
            dr = abs(ref_rgb[ri] - our_rgb[oi])
            dg = abs(ref_rgb[ri + 1] - our_rgb[oi + 1])
            db = abs(ref_rgb[ri + 2] - our_rgb[oi + 2])
            mx = dr if dr >= dg and dr >= db else (dg if dg >= db else db)
            di = p3 + x * 3
            if mx == 0:
                out[di] = 16
                out[di + 1] = 24
                out[di + 2] = 32
            elif mx <= 16:
                out[di] = 20
                out[di + 1] = min(255, 60 + mx * 10)
                out[di + 2] = 180
            else:
                out[di] = min(255, mx * 3)
                out[di + 1] = max(0, 255 - mx * 2)
                out[di + 2] = 24

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(encode_png_rgb(out_w, h, bytes(out)))


def compare_rgb_images(
    ref_w: int,
    ref_h: int,
    ref_rgb: bytes,
    our_w: int,
    our_h: int,
    our_rgb: bytes,
) -> Dict[str, float]:
    """Computes whole-slide and foreground-only exact/within4/within16/MAE/SSIM."""
    w = min(ref_w, our_w)
    h = min(ref_h, our_h)
    total = w * h
    if total == 0:
        return {}

    exact = 0
    within4 = 0
    within16 = 0
    pm1_within16 = 0
    fg_total = 0
    fg_exact = 0
    fg_within16 = 0
    fg_pm1_within16 = 0
    ink_inter = 0
    ink_pm1_inter = 0
    sum_abs = 0
    fg_sum_abs = 0

    # Global + 8x8 block SSIM accumulators (fast luminance approximation)
    bw = w // 8
    bh = h // 8
    luma_ref = array.array("f", [0.0]) * total
    luma_our = array.array("f", [0.0]) * total

    ref_stride = ref_w * 3
    our_stride = our_w * 3

    for y in range(h):
        ro = y * ref_stride
        oo = y * our_stride
        row_px = y * w
        y_lo = y - 1 if y > 0 else 0
        y_hi = y + 1 if y + 1 < h else h - 1
        for x in range(w):
            ri = ro + x * 3
            oi = oo + x * 3
            r1 = ref_rgb[ri]
            g1 = ref_rgb[ri + 1]
            b1 = ref_rgb[ri + 2]
            r2 = our_rgb[oi]
            g2 = our_rgb[oi + 1]
            b2 = our_rgb[oi + 2]

            dr = abs(r1 - r2)
            dg = abs(g1 - g2)
            db = abs(b1 - b2)
            mx = dr if dr >= dg and dr >= db else (dg if dg >= db else db)
            sum_abs += dr + dg + db
            is_w16 = mx <= 16
            if mx == 0:
                exact += 1
                within4 += 1
                within16 += 1
            elif mx <= 4:
                within4 += 1
                within16 += 1
            elif is_w16:
                within16 += 1

            is_pm1 = is_w16
            if not is_pm1:
                x_lo = x - 1 if x > 0 else 0
                x_hi = x + 1 if x + 1 < w else w - 1
                # True bidirectional symmetric ±1px match:
                # our(x,y) matches some ref(nx,ny) in 3x3 AND ref(x,y) matches some our(nx,ny) in 3x3
                our_to_ref = False
                for ny in range(y_lo, y_hi + 1):
                    nro = ny * ref_stride
                    for nx in range(x_lo, x_hi + 1):
                        ni = nro + nx * 3
                        if (
                            abs(ref_rgb[ni] - r2) <= 16
                            and abs(ref_rgb[ni + 1] - g2) <= 16
                            and abs(ref_rgb[ni + 2] - b2) <= 16
                        ):
                            our_to_ref = True
                            break
                    if our_to_ref:
                        break
                if our_to_ref:
                    ref_to_our = False
                    for ny in range(y_lo, y_hi + 1):
                        noo = ny * our_stride
                        for nx in range(x_lo, x_hi + 1):
                            ni = noo + nx * 3
                            if (
                                abs(our_rgb[ni] - r1) <= 16
                                and abs(our_rgb[ni + 1] - g1) <= 16
                                and abs(our_rgb[ni + 2] - b1) <= 16
                            ):
                                ref_to_our = True
                                break
                        if ref_to_our:
                            break
                    is_pm1 = ref_to_our
            if is_pm1:
                pm1_within16 += 1

            # Foreground = union of non-near-white pixels (any channel < 250)
            ref_fg = r1 < 250 or g1 < 250 or b1 < 250
            our_fg = r2 < 250 or g2 < 250 or b2 < 250
            if ref_fg or our_fg:
                fg_total += 1
                fg_sum_abs += dr + dg + db
                if ref_fg and our_fg:
                    ink_inter += 1
                    ink_pm1_inter += 1
                else:
                    # Check 3x3 neighborhood for dilated ±1px ink overlap
                    x_lo = x - 1 if x > 0 else 0
                    x_hi = x + 1 if x + 1 < w else w - 1
                    matched_ink = False
                    if ref_fg:
                        for ny in range(y_lo, y_hi + 1):
                            noo = ny * our_stride
                            for nx in range(x_lo, x_hi + 1):
                                ni = noo + nx * 3
                                if our_rgb[ni] < 250 or our_rgb[ni + 1] < 250 or our_rgb[ni + 2] < 250:
                                    matched_ink = True
                                    break
                            if matched_ink:
                                break
                    else:
                        for ny in range(y_lo, y_hi + 1):
                            nro = ny * ref_stride
                            for nx in range(x_lo, x_hi + 1):
                                ni = nro + nx * 3
                                if ref_rgb[ni] < 250 or ref_rgb[ni + 1] < 250 or ref_rgb[ni + 2] < 250:
                                    matched_ink = True
                                    break
                            if matched_ink:
                                break
                    if matched_ink:
                        ink_pm1_inter += 1
                if mx == 0:
                    fg_exact += 1
                    fg_within16 += 1
                elif is_w16:
                    fg_within16 += 1
                if is_pm1:
                    fg_pm1_within16 += 1

            idx = row_px + x
            luma_ref[idx] = 0.299 * r1 + 0.587 * g1 + 0.114 * b1
            luma_our[idx] = 0.299 * r2 + 0.587 * g2 + 0.114 * b2

    # 8x8 block-averaged SSIM (Wang et al. 2004 constants C1=(0.01*255)^2, C2=(0.03*255)^2)
    c1 = 6.5025
    c2 = 58.5225
    ssim_sum = 0.0
    ssim_blocks = 0
    for by in range(bh):
        y0 = by * 8
        for bx in range(bw):
            x0 = bx * 8
            sx = sy = sxx = syy = sxy = 0.0
            for dy in range(8):
                base = (y0 + dy) * w + x0
                for dx in range(8):
                    vx = luma_ref[base + dx]
                    vy = luma_our[base + dx]
                    sx += vx
                    sy += vy
                    sxx += vx * vx
                    syy += vy * vy
                    sxy += vx * vy
            mx_v = sx / 64.0
            my_v = sy / 64.0
            var_x = max(0.0, sxx / 64.0 - mx_v * mx_v)
            var_y = max(0.0, syy / 64.0 - my_v * my_v)
            cov_xy = sxy / 64.0 - mx_v * my_v
            num = (2.0 * mx_v * my_v + c1) * (2.0 * cov_xy + c2)
            den = (mx_v * mx_v + my_v * my_v + c1) * (var_x + var_y + c2)
            ssim_sum += num / den if den > 0.0 else 1.0
            ssim_blocks += 1

    fg_pct = 100.0 * fg_total / total
    fg_w16 = (100.0 * fg_within16 / fg_total) if fg_total > 0 else 100.0
    fg_pm1_w16 = (100.0 * fg_pm1_within16 / fg_total) if fg_total > 0 else 100.0
    fg_ex = (100.0 * fg_exact / fg_total) if fg_total > 0 else 100.0
    ink_iou = (100.0 * ink_inter / fg_total) if fg_total > 0 else 100.0
    ink_iou_pm1 = (100.0 * ink_pm1_inter / fg_total) if fg_total > 0 else 100.0
    fg_mae = (fg_sum_abs / (fg_total * 3.0)) if fg_total > 0 else 0.0

    return {
        "ref_w": ref_w,
        "ref_h": ref_h,
        "our_w": our_w,
        "our_h": our_h,
        "dim_match": ref_w == our_w and ref_h == our_h,
        "is_blank": fg_total == 0,
        "exact_0lsb_pct": round(100.0 * exact / total, 3),
        "within4_pct": round(100.0 * within4 / total, 3),
        "within16_pct": round(100.0 * within16 / total, 3),
        "pm1_within16_pct": round(100.0 * pm1_within16 / total, 3),
        "fg_area_pct": round(fg_pct, 2),
        "fg_exact_pct": round(fg_ex, 3),
        "fg_within16_pct": round(fg_w16, 3),
        "fg_pm1_within16_pct": round(fg_pm1_w16, 3),
        "ink_iou_pct": round(ink_iou, 3),
        "ink_iou_pm1_pct": round(ink_iou_pm1, 3),
        "mae": round(sum_abs / (total * 3.0), 3),
        "fg_mae": round(fg_mae, 3),
        "ssim": round(ssim_sum / max(1, ssim_blocks), 4),
    }


def render_deck_reference(
    soffice: str, pdftoppm: str, deck_path: pathlib.Path, out_dir: pathlib.Path, dpi: int
) -> List[pathlib.Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    # Isolated user profile so parallel runs never lock each other
    profile_dir = out_dir / "ref_profile"
    subprocess.run(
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
            str(deck_path),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    pdfs = list(out_dir.glob("*.pdf"))
    if not pdfs:
        raise RuntimeError(f"Headless reference renderer did not produce a PDF for {deck_path}")
    subprocess.run(
        [pdftoppm, "-png", "-r", str(dpi), str(pdfs[0]), str(out_dir / "slide")],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return sorted(
        out_dir.glob("slide-*.png"),
        key=lambda p: int(p.stem.split("-")[-1]),
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Live pptx5 vs headless reference renderer visual parity suite")
    parser.add_argument("--cli", help="Path to pptx5_cli binary")
    parser.add_argument("--dpi", type=int, default=96, help="Render DPI (default: 96)")
    parser.add_argument("--out-dir", help="Optional directory to save side-by-side diff PNGs and JSON")
    parser.add_argument(
        "--slide",
        action="append",
        help="Specific deck:slide_idx to test (repeatable, relative to repo root)",
    )
    parser.add_argument(
        "--slides-json",
        help="Optional JSON file containing [[deck_rel_path, slide_idx], ...] targets",
    )
    parser.add_argument(
        "--baseline",
        help="Optional visual-baseline.json for per-slide & per-deck regression ratchet enforcement",
    )
    parser.add_argument(
        "--write-baseline",
        help="Optional output path to write updated visual-baseline.json",
    )
    parser.add_argument(
        "--allow-regression",
        action="store_true",
        help="Allow --write-baseline to lower existing per-slide/per-deck metrics or drop slides (requires --reason)",
    )
    parser.add_argument(
        "--reason",
        default="",
        help="Mandatory justification (>= 8 chars) when --allow-regression is passed with --write-baseline",
    )
    parser.add_argument(
        "--max-ssim-drop",
        type=float,
        default=0.03,
        help="Max allowed per-slide/per-deck SSIM drop below baseline (default: 0.03)",
    )
    parser.add_argument(
        "--max-fg-drop",
        type=float,
        default=5.0,
        help="Max allowed per-slide/per-deck FG within16 drop (pp) below baseline (default: 5.0)",
    )
    parser.add_argument(
        "--max-iou-drop",
        type=float,
        default=5.0,
        help="Max allowed per-slide/per-deck ±1px Ink IoU drop (pp) below baseline (default: 5.0)",
    )
    parser.add_argument("--min-within16", "--min-w16", dest="min_within16", type=float, default=0.0, help="Fail if mean within16 < threshold")
    parser.add_argument("--min-fg-within16", "--min-fg-w16", dest="min_fg_within16", type=float, default=0.0, help="Fail if mean FG within16 < threshold")
    parser.add_argument("--min-ssim", type=float, default=0.0, help="Fail if mean SSIM < threshold")
    parser.add_argument("--min-ink-iou", type=float, default=0.0, help="Fail if mean ±1px Ink IoU < threshold")
    parser.add_argument("--min-slide-ssim", type=float, default=0.0, help="Per-slide floor: fail if ANY slide SSIM < threshold")
    parser.add_argument("--min-slide-fg-w16", type=float, default=0.0, help="Per-slide floor: fail if ANY slide FG within16 < threshold")
    parser.add_argument("--min-slide-ink-iou", type=float, default=0.0, help="Per-slide floor: fail if ANY slide ±1px Ink IoU < threshold")
    parser.add_argument("--min-deck-ssim", type=float, default=0.0, help="Per-deck floor: fail if ANY deck mean SSIM < threshold")
    parser.add_argument("--min-deck-fg-w16", type=float, default=0.0, help="Per-deck floor: fail if ANY deck mean FG within16 < threshold")
    parser.add_argument("--min-deck-ink-iou", type=float, default=0.0, help="Per-deck floor: fail if ANY deck mean ±1px Ink IoU < threshold")
    parser.add_argument(
        "--exclude-known-oracle-cjk-drops",
        action="store_true",
        help="Exclude verified headless-oracle CJK blank-drop slides from per-slide floor checks (still reported in full table)",
    )
    parser.add_argument(
        "--baseline-profile",
        choices=("auto", "macos", "linux"),
        default="auto",
        help="Platform baseline profile to enforce/write when baseline JSON contains profiles (default: auto)",
    )
    parser.add_argument(
        "--rounding",
        choices=("exact", "pdf-ceil"),
        default="exact",
        help="Canvas dimension rounding mode passed to pptx5_cli render (default: exact)",
    )
    parser.add_argument(
        "--fail-on-dim-mismatch",
        action="store_true",
        help="Fail if any compared slide has ref_w != our_w or ref_h != our_h",
    )
    parser.add_argument("--jobs", type=int, default=4, help="Parallel deck conversion workers (default: 4)")
    args = parser.parse_args()

    soffice = find_soffice()
    pdftoppm = find_pdftoppm()
    cli = find_pptx5_cli(args.cli)

    targets: List[Tuple[pathlib.Path, int]] = []
    if args.slide:
        for spec in args.slide:
            deck_s, idx_s = spec.rsplit(":", 1)
            p = pathlib.Path(deck_s)
            if not p.is_absolute():
                p = ROOT / p
            if not p.is_file():
                print(f"ERROR: Missing target slide fixture (Fail-Closed): {p}", file=sys.stderr)
                return 2
            targets.append((p, int(idx_s)))
    elif args.slides_json:
        raw_list = json.loads(pathlib.Path(args.slides_json).read_text(encoding="utf-8"))
        for rel, idx in raw_list:
            p = pathlib.Path(rel)
            if not p.is_absolute():
                p = ROOT / p
            if not p.is_file():
                print(f"ERROR: Missing target slide fixture (Fail-Closed): {rel}", file=sys.stderr)
                return 2
            targets.append((p, int(idx)))
    else:
        for rel, idx in DEFAULT_BENCHMARK_SLIDES:
            p = ROOT / rel
            if not p.is_file():
                print(f"ERROR: Missing default benchmark fixture (Fail-Closed): {rel}", file=sys.stderr)
                return 2
            targets.append((p, idx))

    if not targets:
        print("ERROR: No target slides found", file=sys.stderr)
        return 2

    # Group by deck so headless reference renderer converts each deck only once
    deck_order: List[pathlib.Path] = []
    deck_slides: Dict[pathlib.Path, List[int]] = {}
    for p, idx in targets:
        if p not in deck_slides:
            deck_order.append(p)
            deck_slides[p] = []
        deck_slides[p].append(idx)

    save_dir = pathlib.Path(args.out_dir) if args.out_dir else None

    def process_deck(item: Tuple[int, pathlib.Path], td_path: pathlib.Path) -> List[Dict[str, object]]:
        di, deck_path = item
        ref_dir = td_path / f"ref_{di}"
        lo_pages = render_deck_reference(soffice, pdftoppm, deck_path, ref_dir, args.dpi)
        rel_deck = str(deck_path.relative_to(ROOT)) if deck_path.is_relative_to(ROOT) else deck_path.name

        hidden_before: Dict[int, int] = {}
        with zipfile.ZipFile(deck_path) as zf:
            pres_xml = zf.read("ppt/presentation.xml").decode("utf-8", "ignore")
            rels_xml = zf.read("ppt/_rels/presentation.xml.rels").decode("utf-8", "ignore")
            rel_map = {
                m.group(1): m.group(2)
                for m in re.finditer(r'Id="(rId\d+)"[^>]*Target="([^"]+)"', rels_xml)
            }
            rids = re.findall(r'<p:sldId[^>]*r:id="(rId\d+)"', pres_xml)
            hid_count = 0
            for idx_i, rid in enumerate(rids):
                hidden_before[idx_i] = idx_i - hid_count
                tgt = rel_map.get(rid, "").lstrip("/")
                part = tgt if tgt.startswith("ppt/") else f"ppt/{tgt}"
                if part in zf.namelist():
                    head = zf.read(part)[:2048].decode("utf-8", "ignore")
                    if re.search(r'<p:sld\b[^>]*\bshow="0"', head):
                        hid_count += 1

        deck_rows: List[Dict[str, object]] = []
        for s_idx in deck_slides[deck_path]:
            lo_idx = hidden_before.get(s_idx, s_idx)
            if lo_idx >= len(lo_pages):
                raise RuntimeError(
                    f"Fail-Closed: {rel_deck}#{s_idx} requested page {lo_idx} "
                    f"but headless reference renderer emitted only {len(lo_pages)} pages"
                )
            our_png = td_path / f"our_{di}_{s_idx}.png"
            our_svg = td_path / f"our_{di}_{s_idx}.svg"
            render_cmd = [str(cli), "render", str(deck_path), str(s_idx), str(our_png), str(our_svg), str(args.dpi)]
            if args.rounding != "exact":
                render_cmd.extend(["--rounding", args.rounding])
            subprocess.run(
                render_cmd,
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            rw, rh, r_rgb = decode_png_rgb(lo_pages[lo_idx])
            ow, oh, o_rgb = decode_png_rgb(our_png)
            metrics = compare_rgb_images(rw, rh, r_rgb, ow, oh, o_rgb)
            oracle_cjk_drop = (rel_deck, s_idx) in ORACLE_KNOWN_CJK_DROP_SLIDES
            row: Dict[str, object] = {
                "deck": rel_deck,
                "slide": s_idx,
                "oracle_known_cjk_drop": oracle_cjk_drop,
                **metrics,
            }
            deck_rows.append(row)
            if save_dir:
                safe_name = f"{deck_path.stem}_s{s_idx}.png"
                write_side_by_side_diff(save_dir / safe_name, rw, rh, r_rgb, ow, oh, o_rgb)
        return deck_rows

    results: List[Dict[str, object]] = []
    with tempfile.TemporaryDirectory(prefix="pptx5_visual_parity_") as td:
        td_path = pathlib.Path(td)
        max_workers = max(1, min(args.jobs, len(deck_order)))
        with ThreadPoolExecutor(max_workers=max_workers) as pool:
            futs = [pool.submit(process_deck, (di, dp), td_path) for di, dp in enumerate(deck_order)]
            for fut in futs:
                results.extend(fut.result())

    if not results:
        print("ERROR: No slides were compared", file=sys.stderr)
        return 2

    n = len(results)
    mean_exact = sum(float(r["exact_0lsb_pct"]) for r in results) / n
    mean_fg_exact = sum(float(r["fg_exact_pct"]) for r in results) / n
    mean_w4 = sum(float(r["within4_pct"]) for r in results) / n
    mean_w16 = sum(float(r["within16_pct"]) for r in results) / n
    mean_pm1_w16 = sum(float(r["pm1_within16_pct"]) for r in results) / n
    mean_fg_w16 = sum(float(r["fg_within16_pct"]) for r in results) / n
    mean_fg_pm1_w16 = sum(float(r["fg_pm1_within16_pct"]) for r in results) / n
    mean_ink_iou = sum(float(r["ink_iou_pct"]) for r in results) / n
    mean_ink_iou_pm1 = sum(float(r["ink_iou_pm1_pct"]) for r in results) / n
    mean_mae = sum(float(r["mae"]) for r in results) / n
    mean_fg_mae = sum(float(r["fg_mae"]) for r in results) / n
    mean_ssim = sum(float(r["ssim"]) for r in results) / n

    blank_rows = [r for r in results if bool(r.get("is_blank"))]
    non_blank_rows = [r for r in results if not bool(r.get("is_blank"))]
    nb_n = len(non_blank_rows)
    nb_mean_exact = (sum(float(r["exact_0lsb_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_fg_exact = (sum(float(r["fg_exact_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_w16 = (sum(float(r["within16_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_fg_w16 = (sum(float(r["fg_within16_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_ink_iou = (sum(float(r["ink_iou_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_ink_iou_pm1 = (sum(float(r["ink_iou_pm1_pct"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_mae = (sum(float(r["mae"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0
    nb_mean_ssim = (sum(float(r["ssim"]) for r in non_blank_rows) / nb_n) if nb_n else 0.0

    dim_matches = sum(1 for r in results if bool(r.get("dim_match")))
    dim_mismatches = n - dim_matches
    exact_100_non_blank = sum(
        1
        for r in non_blank_rows
        if bool(r.get("dim_match")) and float(r["exact_0lsb_pct"]) == 100.0
    )

    # Per-deck aggregation
    deck_agg: Dict[str, List[Dict[str, object]]] = {}
    for r in results:
        deck_agg.setdefault(str(r["deck"]), []).append(r)

    deck_summaries: List[Dict[str, object]] = []
    for rel_deck, rows in deck_agg.items():
        gated_rows = [
            r for r in rows if not (args.exclude_known_oracle_cjk_drops and r.get("oracle_known_cjk_drop"))
        ] or rows
        dn = len(gated_rows)
        deck_summaries.append(
            {
                "deck": rel_deck,
                "slides": len(rows),
                "mean_within16_pct": round(sum(float(r["within16_pct"]) for r in gated_rows) / dn, 3),
                "mean_fg_within16_pct": round(sum(float(r["fg_within16_pct"]) for r in gated_rows) / dn, 3),
                "mean_ink_iou_pm1_pct": round(sum(float(r["ink_iou_pm1_pct"]) for r in gated_rows) / dn, 3),
                "mean_ssim": round(sum(float(r["ssim"]) for r in gated_rows) / dn, 4),
                "min_slide_ssim": round(min(float(r["ssim"]) for r in gated_rows), 4),
                "min_slide_fg_within16_pct": round(min(float(r["fg_within16_pct"]) for r in gated_rows), 3),
                "min_slide_ink_iou_pm1_pct": round(min(float(r["ink_iou_pm1_pct"]) for r in gated_rows), 3),
            }
        )

    gated_slides = [
        r for r in results if not (args.exclude_known_oracle_cjk_drops and r.get("oracle_known_cjk_drop"))
    ]
    min_slide_ssim_row = min(gated_slides, key=lambda r: float(r["ssim"]))
    min_slide_fg_row = min(gated_slides, key=lambda r: float(r["fg_within16_pct"]))
    min_slide_iou_row = min(gated_slides, key=lambda r: float(r["ink_iou_pm1_pct"]))
    min_deck_ssim_row = min(deck_summaries, key=lambda d: float(d["mean_ssim"]))
    min_deck_fg_row = min(deck_summaries, key=lambda d: float(d["mean_fg_within16_pct"]))
    min_deck_iou_row = min(deck_summaries, key=lambda d: float(d["mean_ink_iou_pm1_pct"]))

    print(
        f"{'Deck#Slide':44} {'Ref/Our':18} {'0LSB%':7} {'FG0%':7} {'w16%':7} {'FG_w16%':8} {'FG±1%':7} {'InkIoU%':8} {'IoU±1%':8} {'MAE':7} {'SSIM':7}"
    )
    print("-" * 142)
    for r in results:
        tag = "*" if r.get("oracle_known_cjk_drop") else (" [BLANK]" if r.get("is_blank") else "")
        label = f"{pathlib.Path(str(r['deck'])).name}#{r['slide']}{tag}"
        dm = "" if r.get("dim_match") else "!"
        sz = f"{r['ref_w']}x{r['ref_h']}/{r['our_w']}x{r['our_h']}{dm}"
        print(
            f"{label:44} {sz:18} {r['exact_0lsb_pct']:6.2f}% {r['fg_exact_pct']:6.2f}% "
            f"{r['within16_pct']:6.2f}% {r['fg_within16_pct']:7.2f}% {r['fg_pm1_within16_pct']:6.2f}% "
            f"{r['ink_iou_pct']:7.2f}% {r['ink_iou_pm1_pct']:7.2f}% "
            f"{r['mae']:7.3f} {r['ssim']:7.4f}"
        )
    print("-" * 142)
    print(
        f"{'MEAN ALL (' + str(n) + ' slides / ' + str(len(deck_order)) + ' decks)':44} {'':18} "
        f"{mean_exact:6.2f}% {mean_fg_exact:6.2f}% {mean_w16:6.2f}% {mean_fg_w16:7.2f}% {mean_fg_pm1_w16:6.2f}% "
        f"{mean_ink_iou:7.2f}% {mean_ink_iou_pm1:7.2f}% {mean_mae:7.3f} {mean_ssim:7.4f}"
    )
    if nb_n > 0:
        print(
            f"{'NON-BLANK (' + str(nb_n) + ' slides; ' + str(len(blank_rows)) + ' blank)':44} {'':18} "
            f"{nb_mean_exact:6.2f}% {nb_mean_fg_exact:6.2f}% {nb_mean_w16:6.2f}% {nb_mean_fg_w16:7.2f}% {'':7} "
            f"{nb_mean_ink_iou:7.2f}% {nb_mean_ink_iou_pm1:7.2f}% {nb_mean_mae:7.3f} {nb_mean_ssim:7.4f}"
        )
    print(
        f"STRICT_IDENTITY: rounding={args.rounding} dim_matches={dim_matches}/{n} "
        f"(mismatches={dim_mismatches}) blank_slides={len(blank_rows)} "
        f"non_blank_exact_100={exact_100_non_blank}/{nb_n}"
    )
    print(
        f"FLOORS (gated={len(gated_slides)}/{n} slides): "
        f"min_slide_ssim={min_slide_ssim_row['ssim']:.4f} ({pathlib.Path(str(min_slide_ssim_row['deck'])).name}#{min_slide_ssim_row['slide']}), "
        f"min_slide_fg_w16={min_slide_fg_row['fg_within16_pct']:.2f}% ({pathlib.Path(str(min_slide_fg_row['deck'])).name}#{min_slide_fg_row['slide']}), "
        f"min_slide_ink_iou_pm1={min_slide_iou_row['ink_iou_pm1_pct']:.2f}% ({pathlib.Path(str(min_slide_iou_row['deck'])).name}#{min_slide_iou_row['slide']})"
    )
    print(
        f"DECK_FLOORS ({len(deck_summaries)} decks): "
        f"min_deck_ssim={min_deck_ssim_row['mean_ssim']:.4f} ({pathlib.Path(str(min_deck_ssim_row['deck'])).name}), "
        f"min_deck_fg_w16={min_deck_fg_row['mean_fg_within16_pct']:.2f}% ({pathlib.Path(str(min_deck_fg_row['deck'])).name}), "
        f"min_deck_ink_iou_pm1={min_deck_iou_row['mean_ink_iou_pm1_pct']:.2f}% ({pathlib.Path(str(min_deck_iou_row['deck'])).name})"
    )

    floor_failures: List[str] = []
    if args.fail_on_dim_mismatch and dim_mismatches > 0:
        for r in results:
            if not r.get("dim_match"):
                lbl = f"{pathlib.Path(str(r['deck'])).name}#{r['slide']}"
                floor_failures.append(
                    f"dim_mismatch {lbl} ref={r['ref_w']}x{r['ref_h']} our={r['our_w']}x{r['our_h']}"
                )
    if mean_w16 < args.min_within16:
        floor_failures.append(f"mean_within16 {mean_w16:.3f}% < {args.min_within16:.3f}%")
    if mean_fg_w16 < args.min_fg_within16:
        floor_failures.append(f"mean_fg_within16 {mean_fg_w16:.3f}% < {args.min_fg_within16:.3f}%")
    if mean_ssim < args.min_ssim:
        floor_failures.append(f"mean_ssim {mean_ssim:.4f} < {args.min_ssim:.4f}")
    if mean_ink_iou_pm1 < args.min_ink_iou:
        floor_failures.append(f"mean_ink_iou_pm1 {mean_ink_iou_pm1:.3f}% < {args.min_ink_iou:.3f}%")
    for r in gated_slides:
        lbl = f"{pathlib.Path(str(r['deck'])).name}#{r['slide']}"
        if float(r["ssim"]) < args.min_slide_ssim:
            floor_failures.append(f"slide {lbl} ssim={r['ssim']:.4f} < {args.min_slide_ssim:.4f}")
        if float(r["fg_within16_pct"]) < args.min_slide_fg_w16:
            floor_failures.append(
                f"slide {lbl} fg_w16={r['fg_within16_pct']:.2f}% < {args.min_slide_fg_w16:.2f}%"
            )
        if float(r["ink_iou_pm1_pct"]) < args.min_slide_ink_iou:
            floor_failures.append(
                f"slide {lbl} ink_iou_pm1={r['ink_iou_pm1_pct']:.2f}% < {args.min_slide_ink_iou:.2f}%"
            )
    for d in deck_summaries:
        dname = pathlib.Path(str(d["deck"])).name
        if float(d["mean_ssim"]) < args.min_deck_ssim:
            floor_failures.append(f"deck {dname} ssim={d['mean_ssim']:.4f} < {args.min_deck_ssim:.4f}")
        if float(d["mean_fg_within16_pct"]) < args.min_deck_fg_w16:
            floor_failures.append(
                f"deck {dname} fg_w16={d['mean_fg_within16_pct']:.2f}% < {args.min_deck_fg_w16:.2f}%"
            )
        if float(d["mean_ink_iou_pm1_pct"]) < args.min_deck_ink_iou:
            floor_failures.append(
                f"deck {dname} ink_iou_pm1={d['mean_ink_iou_pm1_pct']:.2f}% < {args.min_deck_ink_iou:.2f}%"
            )

    resolved_profile = (
        "macos"
        if sys.platform == "darwin"
        else ("linux" if sys.platform.startswith("linux") else "macos")
    ) if args.baseline_profile == "auto" else args.baseline_profile

    ratchet_failures: List[str] = []
    if args.baseline:
        base_doc = json.loads(pathlib.Path(args.baseline).read_text(encoding="utf-8"))
        if isinstance(base_doc.get("profiles"), dict):
            profiles_map = base_doc["profiles"]
            if resolved_profile not in profiles_map:
                ratchet_failures.append(
                    f"ratchet missing baseline profile '{resolved_profile}' in {args.baseline} "
                    f"(available: {sorted(profiles_map.keys())})"
                )
                base_slides = {}
                base_decks = {}
            else:
                prof = profiles_map[resolved_profile]
                base_slides = prof.get("slides_baseline", {})
                base_decks = prof.get("decks_baseline", {})
            print(f"VISUAL_BASELINE_PROFILE={resolved_profile} baseline={args.baseline}")
        else:
            base_slides = base_doc.get("slides_baseline", {})
            base_decks = base_doc.get("decks_baseline", {})
        measured_slide_map = {f"{r['deck']}#{r['slide']}": r for r in results}
        measured_deck_map = {str(d["deck"]): d for d in deck_summaries}

        for key, b_metrics in base_slides.items():
            if key not in measured_slide_map:
                ratchet_failures.append(f"ratchet missing baseline slide: {key}")
                continue
            r = measured_slide_map[key]
            if args.exclude_known_oracle_cjk_drops and r.get("oracle_known_cjk_drop"):
                continue
            b_ssim = float(b_metrics["ssim"])
            b_fg = float(b_metrics["fg_within16_pct"])
            b_iou = float(b_metrics["ink_iou_pm1_pct"])
            if float(r["ssim"]) + 1e-9 < b_ssim - args.max_ssim_drop:
                ratchet_failures.append(
                    f"ratchet slide {key} ssim={r['ssim']:.4f} < baseline {b_ssim:.4f} - {args.max_ssim_drop:.4f}"
                )
            if float(r["fg_within16_pct"]) + 1e-9 < b_fg - args.max_fg_drop:
                ratchet_failures.append(
                    f"ratchet slide {key} fg_w16={r['fg_within16_pct']:.2f}% < baseline {b_fg:.2f}% - {args.max_fg_drop:.2f}%"
                )
            if float(r["ink_iou_pm1_pct"]) + 1e-9 < b_iou - args.max_iou_drop:
                ratchet_failures.append(
                    f"ratchet slide {key} ink_iou_pm1={r['ink_iou_pm1_pct']:.2f}% < baseline {b_iou:.2f}% - {args.max_iou_drop:.2f}%"
                )

        for deck_key, b_d in base_decks.items():
            if deck_key not in measured_deck_map:
                ratchet_failures.append(f"ratchet missing baseline deck: {deck_key}")
                continue
            d = measured_deck_map[deck_key]
            b_ssim = float(b_d["mean_ssim"])
            b_fg = float(b_d["mean_fg_within16_pct"])
            b_iou = float(b_d["mean_ink_iou_pm1_pct"])
            if float(d["mean_ssim"]) + 1e-9 < b_ssim - args.max_ssim_drop:
                ratchet_failures.append(
                    f"ratchet deck {deck_key} ssim={d['mean_ssim']:.4f} < baseline {b_ssim:.4f} - {args.max_ssim_drop:.4f}"
                )
            if float(d["mean_fg_within16_pct"]) + 1e-9 < b_fg - args.max_fg_drop:
                ratchet_failures.append(
                    f"ratchet deck {deck_key} fg_w16={d['mean_fg_within16_pct']:.2f}% < baseline {b_fg:.2f}% - {args.max_fg_drop:.2f}%"
                )
            if float(d["mean_ink_iou_pm1_pct"]) + 1e-9 < b_iou - args.max_iou_drop:
                ratchet_failures.append(
                    f"ratchet deck {deck_key} ink_iou_pm1={d['mean_ink_iou_pm1_pct']:.2f}% < baseline {b_iou:.2f}% - {args.max_iou_drop:.2f}%"
                )
        floor_failures.extend(ratchet_failures)

    if args.write_baseline:
        profile_entry = {
            "oracle_type": (
                f"open-source headless soffice PDF-to-PNG converter ({resolved_profile}, {args.dpi} DPI, "
                "Carlito/Caladea/Liberation/DejaVu/Noto-CJK)"
            ),
            "summary": {
                "mean_exact_0lsb_pct": round(mean_exact, 3),
                "mean_fg_exact_pct": round(mean_fg_exact, 3),
                "mean_within16_pct": round(mean_w16, 3),
                "mean_fg_within16_pct": round(mean_fg_w16, 3),
                "mean_ink_iou_pct": round(mean_ink_iou, 3),
                "mean_ink_iou_pm1_pct": round(mean_ink_iou_pm1, 3),
                "mean_mae": round(mean_mae, 3),
                "mean_ssim": round(mean_ssim, 4),
                "dim_matches": dim_matches,
                "dim_mismatches": dim_mismatches,
                "non_blank_slides": nb_n,
                "blank_slides": len(blank_rows),
                "non_blank_mean_exact_0lsb_pct": round(nb_mean_exact, 3),
                "non_blank_mean_fg_exact_pct": round(nb_mean_fg_exact, 3),
                "non_blank_mean_fg_within16_pct": round(nb_mean_fg_w16, 3),
                "non_blank_mean_ssim": round(nb_mean_ssim, 4),
            },
            "decks_baseline": {
                str(d["deck"]): {
                    "slides": d["slides"],
                    "mean_within16_pct": d["mean_within16_pct"],
                    "mean_fg_within16_pct": d["mean_fg_within16_pct"],
                    "mean_ink_iou_pm1_pct": d["mean_ink_iou_pm1_pct"],
                    "mean_ssim": d["mean_ssim"],
                }
                for d in sorted(deck_summaries, key=lambda x: str(x["deck"]))
            },
            "slides_baseline": {
                f"{r['deck']}#{r['slide']}": {
                    "exact_0lsb_pct": r["exact_0lsb_pct"],
                    "fg_exact_pct": r["fg_exact_pct"],
                    "dim_match": bool(r.get("dim_match", False)),
                    "is_blank": bool(r.get("is_blank", False)),
                    "within16_pct": r["within16_pct"],
                    "fg_within16_pct": r["fg_within16_pct"],
                    "ink_iou_pct": r["ink_iou_pct"],
                    "ink_iou_pm1_pct": r["ink_iou_pm1_pct"],
                    "mae": r["mae"],
                    "ssim": r["ssim"],
                    "oracle_known_cjk_drop": bool(r.get("oracle_known_cjk_drop", False)),
                }
                for r in sorted(results, key=lambda x: (str(x["deck"]), int(x["slide"])))
            },
        }
        bp = pathlib.Path(args.write_baseline)
        existing_profiles: Dict[str, object] = {}
        if bp.is_file():
            try:
                prev = json.loads(bp.read_text(encoding="utf-8"))
                if isinstance(prev.get("profiles"), dict):
                    existing_profiles = dict(prev["profiles"])
                elif "slides_baseline" in prev and "decks_baseline" in prev:
                    existing_profiles["macos"] = {
                        "oracle_type": prev.get("oracle_type", ""),
                        "summary": prev.get("summary", {}),
                        "decks_baseline": prev["decks_baseline"],
                        "slides_baseline": prev["slides_baseline"],
                    }
            except json.JSONDecodeError:
                existing_profiles = {}
        prev_profile = existing_profiles.get(resolved_profile)
        if isinstance(prev_profile, dict):
            prev_slides = prev_profile.get("slides_baseline", {})
            prev_decks = prev_profile.get("decks_baseline", {})
            new_slides = profile_entry["slides_baseline"]
            new_decks = profile_entry["decks_baseline"]
            mono_violations: List[str] = []
            for skey, pv in prev_slides.items():
                if skey not in new_slides:
                    mono_violations.append(f"dropped baseline slide: {skey}")
                    continue
                nv = new_slides[skey]
                if pv.get("oracle_known_cjk_drop") or nv.get("oracle_known_cjk_drop"):
                    continue
                if float(nv["ssim"]) + 1e-6 < float(pv["ssim"]):
                    mono_violations.append(
                        f"slide {skey} ssim lowered {pv['ssim']:.4f} -> {nv['ssim']:.4f}"
                    )
                if float(nv["fg_within16_pct"]) + 1e-3 < float(pv["fg_within16_pct"]):
                    mono_violations.append(
                        f"slide {skey} fg_w16 lowered {pv['fg_within16_pct']:.2f}% -> {nv['fg_within16_pct']:.2f}%"
                    )
                if float(nv["ink_iou_pm1_pct"]) + 1e-3 < float(pv["ink_iou_pm1_pct"]):
                    mono_violations.append(
                        f"slide {skey} ink_iou_pm1 lowered {pv['ink_iou_pm1_pct']:.2f}% -> {nv['ink_iou_pm1_pct']:.2f}%"
                    )
            for dkey, pd in prev_decks.items():
                if dkey not in new_decks:
                    mono_violations.append(f"dropped baseline deck: {dkey}")
                    continue
                nd = new_decks[dkey]
                if float(nd["mean_ssim"]) + 1e-6 < float(pd["mean_ssim"]):
                    mono_violations.append(
                        f"deck {dkey} mean_ssim lowered {pd['mean_ssim']:.4f} -> {nd['mean_ssim']:.4f}"
                    )
                if float(nd["mean_fg_within16_pct"]) + 1e-3 < float(pd["mean_fg_within16_pct"]):
                    mono_violations.append(
                        f"deck {dkey} mean_fg_w16 lowered {pd['mean_fg_within16_pct']:.2f}% -> {nd['mean_fg_within16_pct']:.2f}%"
                    )
                if float(nd["mean_ink_iou_pm1_pct"]) + 1e-3 < float(pd["mean_ink_iou_pm1_pct"]):
                    mono_violations.append(
                        f"deck {dkey} mean_ink_iou_pm1 lowered {pd['mean_ink_iou_pm1_pct']:.2f}% -> {nd['mean_ink_iou_pm1_pct']:.2f}%"
                    )
            if mono_violations:
                if not args.allow_regression:
                    print(
                        f"MONOTONIC BASELINE GUARD FAILED ({len(mono_violations)} regressions/drops in profile '{resolved_profile}'). "
                        "Pass --allow-regression --reason \"...\" to override:",
                        file=sys.stderr,
                    )
                    for mv in mono_violations[:25]:
                        print(f"  - {mv}", file=sys.stderr)
                    if len(mono_violations) > 25:
                        print(f"  ... and {len(mono_violations) - 25} more", file=sys.stderr)
                    return 3
                if len(args.reason.strip()) < 8:
                    print(
                        "ERROR: --allow-regression requires --reason \"...\" with at least 8 non-whitespace characters",
                        file=sys.stderr,
                    )
                    return 2
                profile_entry["regression_override_reason"] = args.reason.strip()
        existing_profiles[resolved_profile] = profile_entry
        primary = existing_profiles.get("macos", profile_entry)
        baseline_payload = {
            "schema_version": 2,
            "default_profile": "macos",
            "oracle_type": primary.get("oracle_type", profile_entry["oracle_type"]) if isinstance(primary, dict) else profile_entry["oracle_type"],
            "dpi": args.dpi,
            "slides": n,
            "gated_slides": len(gated_slides),
            "decks": len(deck_order),
            "summary": primary["summary"] if isinstance(primary, dict) else profile_entry["summary"],
            "profiles": existing_profiles,
            "decks_baseline": primary["decks_baseline"] if isinstance(primary, dict) else profile_entry["decks_baseline"],
            "slides_baseline": primary["slides_baseline"] if isinstance(primary, dict) else profile_entry["slides_baseline"],
        }
        bp.parent.mkdir(parents=True, exist_ok=True)
        bp.write_text(json.dumps(baseline_payload, indent=2) + "\n", encoding="utf-8")
        print(f"WROTE_VISUAL_BASELINE={bp} profile={resolved_profile} slides={n} decks={len(deck_order)}")

    summary = {
        "oracle_type": "open-source headless soffice PDF-to-PNG converter (not a proprietary desktop app)",
        "slides": n,
        "non_blank_slides": nb_n,
        "blank_slides": len(blank_rows),
        "gated_slides": len(gated_slides),
        "decks": len(deck_order),
        "dpi": args.dpi,
        "rounding": args.rounding,
        "dim_matches": dim_matches,
        "dim_mismatches": dim_mismatches,
        "non_blank_exact_100": exact_100_non_blank,
        "soffice": soffice,
        "mean_exact_0lsb_pct": round(mean_exact, 3),
        "mean_fg_exact_pct": round(mean_fg_exact, 3),
        "mean_within4_pct": round(mean_w4, 3),
        "mean_within16_pct": round(mean_w16, 3),
        "mean_pm1_within16_pct": round(mean_pm1_w16, 3),
        "mean_fg_within16_pct": round(mean_fg_w16, 3),
        "mean_fg_pm1_within16_pct": round(mean_fg_pm1_w16, 3),
        "mean_ink_iou_pct": round(mean_ink_iou, 3),
        "mean_ink_iou_pm1_pct": round(mean_ink_iou_pm1, 3),
        "mean_mae": round(mean_mae, 3),
        "mean_fg_mae": round(mean_fg_mae, 3),
        "mean_ssim": round(mean_ssim, 4),
        "non_blank_summary": {
            "mean_exact_0lsb_pct": round(nb_mean_exact, 3),
            "mean_fg_exact_pct": round(nb_mean_fg_exact, 3),
            "mean_within16_pct": round(nb_mean_w16, 3),
            "mean_fg_within16_pct": round(nb_mean_fg_w16, 3),
            "mean_ink_iou_pct": round(nb_mean_ink_iou, 3),
            "mean_ink_iou_pm1_pct": round(nb_mean_ink_iou_pm1, 3),
            "mean_mae": round(nb_mean_mae, 3),
            "mean_ssim": round(nb_mean_ssim, 4),
        },
        "floors": {
            "min_slide_ssim": min_slide_ssim_row["ssim"],
            "min_slide_fg_within16_pct": min_slide_fg_row["fg_within16_pct"],
            "min_slide_ink_iou_pm1_pct": min_slide_iou_row["ink_iou_pm1_pct"],
            "min_deck_ssim": min_deck_ssim_row["mean_ssim"],
            "min_deck_fg_within16_pct": min_deck_fg_row["mean_fg_within16_pct"],
            "min_deck_ink_iou_pm1_pct": min_deck_iou_row["mean_ink_iou_pm1_pct"],
        },
        "floor_failures": floor_failures,
        "decks_summary": deck_summaries,
        "rows": results,
    }
    if save_dir:
        save_dir.mkdir(parents=True, exist_ok=True)
        (save_dir / "parity_summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")

    ok = len(floor_failures) == 0
    if floor_failures:
        for ff in floor_failures:
            print(f"FLOOR FAILURE: {ff}", file=sys.stderr)
    print(
        f"VISUAL_PARITY_REFERENCE={'PASS' if ok else 'FAIL'} slides={n} (non_blank={nb_n}, blank={len(blank_rows)}) "
        f"decks={len(deck_order)} dim_matches={dim_matches}/{n} "
        f"exact={mean_exact:.3f}% fg_exact={mean_fg_exact:.3f}% within16={mean_w16:.3f}% pm1_w16={mean_pm1_w16:.3f}% "
        f"fg_within16={mean_fg_w16:.3f}% fg_pm1_w16={mean_fg_pm1_w16:.3f}% "
        f"ink_iou={mean_ink_iou:.3f}% ink_iou_pm1={mean_ink_iou_pm1:.3f}% "
        f"mae={mean_mae:.3f} ssim={mean_ssim:.4f} floor_failures={len(floor_failures)}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
