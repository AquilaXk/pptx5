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
import json
import math
import os
import pathlib
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from typing import Dict, List, Optional, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]

DEFAULT_BENCHMARK_SLIDES: List[Tuple[str, int]] = [
    # Permissive upstream corpus slice 1 (5 decks, 15 slides)
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 2),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx", 7),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 3),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 4),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx", 16),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 5),
    ("tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx", 8),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 0),
    ("tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx", 17),
    ("tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx", 0),
    # Permissive upstream corpus slice 2 (5 decks, 5 slides)
    ("tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/dml-fill.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/cht-charts.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx", 0),
    ("tests/fixtures/upstream_samples/python-pptx/shp-autoshape-adjustments.pptx", 0),
    # Permissive upstream corpus slice 3 (2 decks, 2 slides)
    (
        "tests/fixtures/upstream_samples/pptx-renderer/"
        "docs__example__embedded-font__source.pptx",
        0,
    ),
    (
        "tests/fixtures/upstream_samples/pptx-renderer/"
        "docs__example__table-stale-frame__source.pptx",
        0,
    ),
    # Permissive upstream corpus slice 4 (5 decks, 7 slides)
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/backgrounds.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-poi/bar-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/line-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/WithMaster.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/WithMaster.pptx", 1),
    # Permissive upstream corpus slice 5 (4 decks, 5 slides — all non-blank content slides)
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_charts.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-poi/pie-chart.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_groups.pptx", 1),
    ("tests/fixtures/upstream_samples/apache-tika/testPPT_masterFooter.pptx", 0),
    ("tests/fixtures/upstream_samples/apache-tika/testWordArt.pptx", 0),
    # Permissive upstream corpus slice 6 (1 deck, 2 slides)
    ("tests/fixtures/upstream_samples/pptxtojson_ghpages/test.pptx", 0),
    ("tests/fixtures/upstream_samples/pptxtojson_ghpages/test.pptx", 2),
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
            if r1 < 250 or g1 < 250 or b1 < 250 or r2 < 250 or g2 < 250 or b2 < 250:
                fg_total += 1
                fg_sum_abs += dr + dg + db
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
    fg_mae = (fg_sum_abs / (fg_total * 3.0)) if fg_total > 0 else 0.0

    return {
        "ref_w": ref_w,
        "ref_h": ref_h,
        "our_w": our_w,
        "our_h": our_h,
        "exact_0lsb_pct": round(100.0 * exact / total, 3),
        "within4_pct": round(100.0 * within4 / total, 3),
        "within16_pct": round(100.0 * within16 / total, 3),
        "pm1_within16_pct": round(100.0 * pm1_within16 / total, 3),
        "fg_area_pct": round(fg_pct, 2),
        "fg_exact_pct": round(fg_ex, 3),
        "fg_within16_pct": round(fg_w16, 3),
        "fg_pm1_within16_pct": round(fg_pm1_w16, 3),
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
    parser.add_argument("--min-within16", "--min-w16", dest="min_within16", type=float, default=0.0, help="Fail if mean within16 < threshold")
    parser.add_argument("--min-fg-within16", "--min-fg-w16", dest="min_fg_within16", type=float, default=0.0, help="Fail if mean FG within16 < threshold")
    parser.add_argument("--min-ssim", type=float, default=0.0, help="Fail if mean SSIM < threshold")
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
    results: List[Dict[str, object]] = []

    with tempfile.TemporaryDirectory(prefix="pptx5_visual_parity_") as td:
        td_path = pathlib.Path(td)
        for di, deck_path in enumerate(deck_order):
            ref_dir = td_path / f"ref_{di}"
            lo_pages = render_deck_reference(soffice, pdftoppm, deck_path, ref_dir, args.dpi)
            rel_deck = str(deck_path.relative_to(ROOT)) if deck_path.is_relative_to(ROOT) else deck_path.name

            # Map pptx5 slide_idx -> reference PDF page index (reference omits hidden slides with show="0")
            import zipfile, re as _re
            hidden_before: Dict[int, int] = {}
            with zipfile.ZipFile(deck_path) as zf:
                pres_xml = zf.read("ppt/presentation.xml").decode("utf-8", "ignore")
                rels_xml = zf.read("ppt/_rels/presentation.xml.rels").decode("utf-8", "ignore")
                rel_map = {
                    m.group(1): m.group(2)
                    for m in _re.finditer(r'Id="(rId\d+)"[^>]*Target="([^"]+)"', rels_xml)
                }
                rids = _re.findall(r'<p:sldId[^>]*r:id="(rId\d+)"', pres_xml)
                hid_count = 0
                for idx_i, rid in enumerate(rids):
                    hidden_before[idx_i] = idx_i - hid_count
                    tgt = rel_map.get(rid, "").lstrip("/")
                    part = tgt if tgt.startswith("ppt/") else f"ppt/{tgt}"
                    if part in zf.namelist():
                        head = zf.read(part)[:2048].decode("utf-8", "ignore")
                        if _re.search(r'<p:sld\b[^>]*\bshow="0"', head):
                            hid_count += 1

            for s_idx in deck_slides[deck_path]:
                lo_idx = hidden_before.get(s_idx, s_idx)
                if lo_idx >= len(lo_pages):
                    print(
                        f"ERROR (Fail-Closed): {rel_deck}#{s_idx} requested page {lo_idx} "
                        f"but headless reference renderer emitted only {len(lo_pages)} pages",
                        file=sys.stderr,
                    )
                    return 2
                our_png = td_path / f"our_{di}_{s_idx}.png"
                our_svg = td_path / f"our_{di}_{s_idx}.svg"
                subprocess.run(
                    [str(cli), "render", str(deck_path), str(s_idx), str(our_png), str(our_svg), str(args.dpi)],
                    check=True,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                rw, rh, r_rgb = decode_png_rgb(lo_pages[lo_idx])
                ow, oh, o_rgb = decode_png_rgb(our_png)
                metrics = compare_rgb_images(rw, rh, r_rgb, ow, oh, o_rgb)
                row = {"deck": rel_deck, "slide": s_idx, **metrics}
                results.append(row)

                if save_dir:
                    safe_name = f"{deck_path.stem}_s{s_idx}.png"
                    write_side_by_side_diff(save_dir / safe_name, rw, rh, r_rgb, ow, oh, o_rgb)

    if not results:
        print("ERROR: No slides were compared", file=sys.stderr)
        return 2

    n = len(results)
    mean_exact = sum(float(r["exact_0lsb_pct"]) for r in results) / n
    mean_w4 = sum(float(r["within4_pct"]) for r in results) / n
    mean_w16 = sum(float(r["within16_pct"]) for r in results) / n
    mean_pm1_w16 = sum(float(r["pm1_within16_pct"]) for r in results) / n
    mean_fg_w16 = sum(float(r["fg_within16_pct"]) for r in results) / n
    mean_fg_pm1_w16 = sum(float(r["fg_pm1_within16_pct"]) for r in results) / n
    mean_mae = sum(float(r["mae"]) for r in results) / n
    mean_fg_mae = sum(float(r["fg_mae"]) for r in results) / n
    mean_ssim = sum(float(r["ssim"]) for r in results) / n

    print(
        f"{'Deck#Slide':44} {'Ref/Our':17} {'0LSB%':7} {'w16%':7} {'±1w16%':7} {'FG_w16%':8} {'FG±1%':7} {'MAE':7} {'SSIM':7}"
    )
    print("-" * 124)
    for r in results:
        label = f"{pathlib.Path(str(r['deck'])).name}#{r['slide']}"
        sz = f"{r['ref_w']}x{r['ref_h']}/{r['our_w']}x{r['our_h']}"
        print(
            f"{label:44} {sz:17} {r['exact_0lsb_pct']:6.2f}% {r['within16_pct']:6.2f}% "
            f"{r['pm1_within16_pct']:6.2f}% {r['fg_within16_pct']:7.2f}% {r['fg_pm1_within16_pct']:6.2f}% "
            f"{r['mae']:7.3f} {r['ssim']:7.4f}"
        )
    print("-" * 124)
    print(
        f"{'MEAN (' + str(n) + ' slides)':44} {'':17} {mean_exact:6.2f}% {mean_w16:6.2f}% "
        f"{mean_pm1_w16:6.2f}% {mean_fg_w16:7.2f}% {mean_fg_pm1_w16:6.2f}% {mean_mae:7.3f} {mean_ssim:7.4f}"
    )

    summary = {
        "slides": n,
        "decks": len(deck_order),
        "dpi": args.dpi,
        "soffice": soffice,
        "mean_exact_0lsb_pct": round(mean_exact, 3),
        "mean_within4_pct": round(mean_w4, 3),
        "mean_within16_pct": round(mean_w16, 3),
        "mean_pm1_within16_pct": round(mean_pm1_w16, 3),
        "mean_fg_within16_pct": round(mean_fg_w16, 3),
        "mean_fg_pm1_within16_pct": round(mean_fg_pm1_w16, 3),
        "mean_mae": round(mean_mae, 3),
        "mean_fg_mae": round(mean_fg_mae, 3),
        "mean_ssim": round(mean_ssim, 4),
        "rows": results,
    }
    if save_dir:
        save_dir.mkdir(parents=True, exist_ok=True)
        (save_dir / "parity_summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")

    ok = (
        mean_w16 >= args.min_within16
        and mean_fg_w16 >= args.min_fg_within16
        and mean_ssim >= args.min_ssim
    )
    print(
        f"VISUAL_PARITY_REFERENCE={'PASS' if ok else 'FAIL'} slides={n} decks={len(deck_order)} "
        f"exact={mean_exact:.3f}% within16={mean_w16:.3f}% pm1_w16={mean_pm1_w16:.3f}% "
        f"fg_within16={mean_fg_w16:.3f}% fg_pm1_w16={mean_fg_pm1_w16:.3f}% "
        f"mae={mean_mae:.3f} ssim={mean_ssim:.4f}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
