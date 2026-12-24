#!/usr/bin/env python3
"""Pixel-level visual parity oracle comparing Rust pptx5-raster (960x720 PNG)
against LibreOffice Impress headless + pdftoppm 96 DPI ground-truth rendering."""

import io
import json
import pathlib
import subprocess
import tempfile
import cv2
import numpy as np
from PIL import Image
from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.enum.shapes import MSO_SHAPE
from pptx.oxml import parse_xml
from pptx.util import Inches

ROOT = pathlib.Path(__file__).resolve().parents[1]


def make_checker_png() -> bytes:
    arr = np.zeros((64, 64, 3), dtype=np.uint8)
    arr[:32, :32] = [229, 57, 53]
    arr[:32, 32:] = [67, 160, 71]
    arr[32:, :32] = [30, 136, 229]
    arr[32:, 32:] = [253, 216, 53]
    buf = io.BytesIO()
    Image.fromarray(arr, mode="RGB").save(buf, format="PNG")
    return buf.getvalue()


def add_clean_shape(slide, mso_kind, x_in, y_in, w_in, h_in, rgb_tuple):
    sh = slide.shapes.add_shape(
        mso_kind, Inches(x_in), Inches(y_in), Inches(w_in), Inches(h_in)
    )
    sh.fill.solid()
    sh.fill.fore_color.rgb = RGBColor(*rgb_tuple)
    sh.line.fill.background()
    sh.shadow.inherit = False
    return sh


def build_parity_deck(deck_path: pathlib.Path, img_path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    blank = prs.slide_layouts[6]

    s0 = prs.slides.add_slide(blank)
    grid0 = [
        (MSO_SHAPE.RECTANGLE, 0.5, 0.5, 2.0, 1.5, (0x1E, 0x88, 0xE5)),
        (MSO_SHAPE.ROUNDED_RECTANGLE, 2.9, 0.5, 2.0, 1.5, (0x43, 0xA0, 0x47)),
        (MSO_SHAPE.OVAL, 5.3, 0.5, 2.0, 1.5, (0xE5, 0x39, 0x35)),
        (MSO_SHAPE.DIAMOND, 7.6, 0.5, 1.9, 1.5, (0xFB, 0x8C, 0x00)),
        (MSO_SHAPE.ISOSCELES_TRIANGLE, 0.5, 2.6, 2.0, 1.6, (0x8E, 0x24, 0xAA)),
        (MSO_SHAPE.RIGHT_TRIANGLE, 2.9, 2.6, 2.0, 1.6, (0x00, 0x89, 0x7B)),
        (MSO_SHAPE.PARALLELOGRAM, 5.3, 2.6, 2.0, 1.6, (0x39, 0x49, 0xAB)),
        (MSO_SHAPE.TRAPEZOID, 7.6, 2.6, 1.9, 1.6, (0xD8, 0x1B, 0x60)),
        (MSO_SHAPE.HEXAGON, 0.5, 4.9, 2.0, 1.8, (0x03, 0x9B, 0xE5)),
        (MSO_SHAPE.OCTAGON, 2.9, 4.9, 2.0, 1.8, (0x7C, 0xB3, 0x42)),
        (MSO_SHAPE.CROSS, 5.3, 4.9, 1.8, 1.8, (0xF4, 0x51, 0x1E)),
        (MSO_SHAPE.DONUT, 7.6, 4.9, 1.8, 1.8, (0x5E, 0x35, 0xB1)),
    ]
    for kind, x, y, w, h, col in grid0:
        add_clean_shape(s0, kind, x, y, w, h, col)

    s1 = prs.slides.add_slide(blank)
    grid1 = [
        (MSO_SHAPE.RIGHT_ARROW, 0.5, 0.6, 2.5, 1.4, (0x1E, 0x88, 0xE5)),
        (MSO_SHAPE.LEFT_ARROW, 3.6, 0.6, 2.5, 1.4, (0xE5, 0x39, 0x35)),
        (MSO_SHAPE.LEFT_RIGHT_ARROW, 6.7, 0.6, 2.7, 1.4, (0x43, 0xA0, 0x47)),
        (MSO_SHAPE.UP_ARROW, 0.6, 2.6, 1.6, 2.0, (0x8E, 0x24, 0xAA)),
        (MSO_SHAPE.DOWN_ARROW, 2.7, 2.6, 1.6, 2.0, (0xFB, 0x8C, 0x00)),
        (MSO_SHAPE.CHEVRON, 4.8, 2.8, 2.1, 1.5, (0x00, 0x89, 0x7B)),
        (MSO_SHAPE.PENTAGON, 7.4, 2.8, 2.0, 1.5, (0x39, 0x49, 0xAB)),
        (MSO_SHAPE.NOTCHED_RIGHT_ARROW, 0.5, 5.2, 2.6, 1.5, (0xD8, 0x1B, 0x60)),
        (MSO_SHAPE.FRAME, 3.7, 5.1, 2.2, 1.7, (0x03, 0x9B, 0xE5)),
        (MSO_SHAPE.REGULAR_PENTAGON, 6.6, 5.0, 2.0, 1.9, (0x54, 0x6E, 0x7A)),
    ]
    for kind, x, y, w, h, col in grid1:
        add_clean_shape(s1, kind, x, y, w, h, col)

    s2 = prs.slides.add_slide(blank)
    rot_sh = add_clean_shape(s2, MSO_SHAPE.RECTANGLE, 0.7, 0.8, 2.4, 1.4, (0x1E, 0x88, 0xE5))
    rot_sh.rotation = 30.0

    pic = s2.shapes.add_picture(str(img_path), Inches(4.0), Inches(0.6), Inches(2.2), Inches(2.2))
    pic.crop_left = 0.0
    pic.crop_top = 0.0
    pic.crop_right = 0.5
    pic.crop_bottom = 0.5

    grp = s2.shapes.add_group_shape()
    g1 = grp.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(0.8), Inches(4.0), Inches(1.8), Inches(1.4))
    g1.fill.solid()
    g1.fill.fore_color.rgb = RGBColor(0x43, 0xA0, 0x47)
    g1.line.fill.background()
    g2 = grp.shapes.add_shape(MSO_SHAPE.DIAMOND, Inches(3.0), Inches(4.0), Inches(1.8), Inches(1.4))
    g2.fill.solid()
    g2.fill.fore_color.rgb = RGBColor(0xE5, 0x39, 0x35)
    g2.line.fill.background()

    cust_sp = parse_xml(
        '<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        '<p:nvSpPr><p:cNvPr id="99" name="CustomPolygon"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>'
        '<p:spPr><a:xfrm><a:off x="5800000" y="3600000"/><a:ext cx="2400000" cy="2000000"/></a:xfrm>'
        '<a:custGeom><a:avLst/><a:gdLst/><a:pathLst><a:path w="1000" h="1000">'
        '<a:moveTo><a:pt x="500" y="0"/></a:moveTo>'
        '<a:lnTo><a:pt x="1000" y="350"/></a:lnTo>'
        '<a:lnTo><a:pt x="800" y="1000"/></a:lnTo>'
        '<a:lnTo><a:pt x="200" y="1000"/></a:lnTo>'
        '<a:lnTo><a:pt x="0" y="350"/></a:lnTo>'
        '<a:close/></a:path></a:pathLst></a:custGeom>'
        '<a:solidFill><a:srgbClr val="8E24AA"/></a:solidFill>'
        '<a:ln><a:noFill/></a:ln></p:spPr></p:sp>'
    )
    s2.shapes._spTree.append(cust_sp)
    prs.save(str(deck_path))


def main() -> None:
    subprocess.run(
        ["cargo", "build", "--release", "--quiet", "--bin", "pptx5_cli"],
        cwd=str(ROOT),
        check=True,
    )
    cli_bin = ROOT / "target" / "release" / "pptx5_cli"
    kernel = np.ones((3, 3), dtype=np.uint8)

    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        img_path = tmp / "checker.png"
        img_path.write_bytes(make_checker_png())
        deck_path = tmp / "parity.pptx"
        build_parity_deck(deck_path, img_path)

        subprocess.run(
            ["libreoffice", "--headless", "--convert-to", "pdf", "--outdir", str(tmp), str(deck_path)],
            check=True,
            capture_output=True,
        )
        subprocess.run(
            ["pdftoppm", "-png", "-r", "96", str(tmp / "parity.pdf"), str(tmp / "lo_ref")],
            check=True,
            capture_output=True,
        )

        results = []
        for slide_idx in range(3):
            ref_png = tmp / f"lo_ref-{slide_idx + 1}.png"
            our_png = tmp / f"our_{slide_idx}.png"
            our_svg = tmp / f"our_{slide_idx}.svg"

            subprocess.run(
                [str(cli_bin), "render", str(deck_path), str(slide_idx), str(our_png), str(our_svg), "96"],
                check=True,
                capture_output=True,
            )

            ref_u8 = np.asarray(Image.open(ref_png).convert("RGB"), dtype=np.uint8)
            our_u8 = np.asarray(Image.open(our_png).convert("RGB"), dtype=np.uint8)
            assert ref_u8.shape == (720, 960, 3) and our_u8.shape == (720, 960, 3)

            diff = np.abs(ref_u8.astype(np.int16) - our_u8.astype(np.int16))
            strict_4lsb = float(np.mean(np.all(diff <= 4, axis=-1)) * 100.0)
            reftest_12lsb = float(np.mean(np.all(diff <= 12, axis=-1)) * 100.0)
            mae = float(np.mean(diff))

            ref_non_bg = np.any(ref_u8 < 250, axis=-1)
            our_non_bg = np.any(our_u8 < 250, axis=-1)
            iou = float(np.sum(ref_non_bg & our_non_bg) / max(1, np.sum(ref_non_bg | our_non_bg)) * 100.0)

            solid_mask = (np.max(ref_u8, axis=-1) - np.min(ref_u8, axis=-1)) > 25
            eroded_interior = cv2.erode(solid_mask.astype(np.uint8), kernel, iterations=2) > 0
            interior_exact = float(
                np.mean(np.all(diff[eroded_interior] <= 2, axis=-1)) * 100.0
            )

            results.append(
                {
                    "slide": slide_idx,
                    "resolution": "960x720",
                    "interior_exact_2lsb_pct": round(interior_exact, 3),
                    "reftest_aa_12lsb_pct": round(reftest_12lsb, 3),
                    "strict_4lsb_pct": round(strict_4lsb, 3),
                    "foreground_iou_pct": round(iou, 3),
                    "mae_rgb_255": round(mae, 3),
                }
            )

        avg_interior = sum(r["interior_exact_2lsb_pct"] for r in results) / len(results)
        avg_reftest = sum(r["reftest_aa_12lsb_pct"] for r in results) / len(results)
        avg_strict4 = sum(r["strict_4lsb_pct"] for r in results) / len(results)
        avg_iou = sum(r["foreground_iou_pct"] for r in results) / len(results)
        avg_mae = sum(r["mae_rgb_255"] for r in results) / len(results)

        summary = {
            "slides": results,
            "avg_interior_exact_2lsb_pct": round(avg_interior, 3),
            "avg_reftest_aa_12lsb_pct": round(avg_reftest, 3),
            "avg_strict_4lsb_pct": round(avg_strict4, 3),
            "avg_foreground_iou_pct": round(avg_iou, 3),
            "avg_mae_rgb_255": round(avg_mae, 3),
        }
        print(json.dumps(summary, indent=2))
        assert avg_interior >= 99.5, f"interior exact parity failed: {avg_interior}%"
        assert avg_reftest >= 99.0, f"reftest AA parity failed: {avg_reftest}%"
        assert avg_iou >= 97.5, f"foreground IoU failed: {avg_iou}%"
        assert avg_mae <= 0.45, f"MAE RGB too high: {avg_mae}"
        print("VISUAL_PARITY=PASS")


if __name__ == "__main__":
    main()
