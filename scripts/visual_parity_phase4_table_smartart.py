#!/usr/bin/env python3
"""Phase 4 DrawingML Table (a:tbl) & SmartArt (dsp:drawing / dgm:dataModel)
960x720 and 1280x720 Pixel-Parity Oracle comparing pptx5-raster against
LibreOffice Impress headless + pdftoppm 96 DPI."""

import glob
import json
import pathlib
import subprocess
import tempfile
import zipfile
import xml.etree.ElementTree as ET
import numpy as np
from PIL import Image
from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.enum.text import MSO_ANCHOR, PP_ALIGN
from pptx.oxml import parse_xml
from pptx.util import Inches, Pt

ROOT = pathlib.Path(__file__).resolve().parents[1]


def set_cell_text(cell, text, size_pt=13, bold=None, rgb=None, align=PP_ALIGN.LEFT, anchor=None):
    tf = cell.text_frame
    tf.word_wrap = True
    if anchor is not None:
        cell.vertical_anchor = anchor
    p = tf.paragraphs[0]
    p.alignment = align
    r = p.add_run()
    r.text = text
    r.font.name = "Calibri"
    r.font.size = Pt(size_pt)
    if bold is not None:
        r.font.bold = bold
    if rgb is not None:
        r.font.color.rgb = RGBColor(*rgb)


def build_phase4_reference_deck(deck_path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    blank = prs.slide_layouts[6]

    s0 = prs.slides.add_slide(blank)
    t0_sh = s0.shapes.add_table(5, 3, Inches(0.4), Inches(0.6), Inches(4.3), Inches(2.5))
    t0 = t0_sh.table
    t0.first_row = True
    t0.horz_banding = True
    headers = ["Region", "Q3 Rev", "Q4 Rev"]
    rows_data = [
        ["APAC", "$142M", "$168M"],
        ["EMEA", "$118M", "$129M"],
        ["AMER", "$215M", "$244M"],
        ["LATAM", "$64M", "$79M"],
    ]
    for c, h in enumerate(headers):
        set_cell_text(t0.cell(0, c), h, size_pt=13, bold=True, rgb=(255, 255, 255))
    for r, rvals in enumerate(rows_data, start=1):
        for c, val in enumerate(rvals):
            set_cell_text(t0.cell(r, c), val, size_pt=12, rgb=(0, 0, 0))

    t1_sh = s0.shapes.add_table(5, 3, Inches(5.1), Inches(0.6), Inches(4.5), Inches(2.5))
    t1 = t1_sh.table
    tpr1 = t1._tbl.tblPr
    tpr1.clear()
    tpr1.set("firstRow", "1")
    tpr1.set("firstCol", "1")
    tpr1.set("lastRow", "1")
    tpr1.set("bandRow", "1")
    tpr1.append(
        parse_xml(
            '<a:tableStyleId xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
            "{E8034E78-7F5D-4C2E-B375-FC64B27BC917}</a:tableStyleId>"
        )
    )
    d_rows = [
        ["Metric", "Base", "Opt"],
        ["Parse", "1.8ms", "0.4ms"],
        ["Query", "2.1ms", "0.01ms"],
        ["Raster", "8.4ms", "3.2ms"],
        ["Total", "12.3ms", "3.6ms"],
    ]
    for r, rvals in enumerate(d_rows):
        for c, val in enumerate(rvals):
            fg = (255, 255, 255) if (r == 0 or (r == 4 and c > 0)) else (0, 0, 0)
            set_cell_text(t1.cell(r, c), val, size_pt=12, bold=(r in (0, 4)), rgb=fg)

    t2_sh = s0.shapes.add_table(4, 3, Inches(0.4), Inches(3.8), Inches(9.2), Inches(2.8))
    t2 = t2_sh.table
    tpr2 = t2._tbl.tblPr
    tpr2.clear()
    tpr2.set("firstRow", "1")
    tpr2.set("bandRow", "1")
    tpr2.append(
        parse_xml(
            '<a:tableStyleId xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
            "{0E3FDE45-AF77-4B5C-9715-49D594BDF05E}</a:tableStyleId>"
        )
    )
    l_rows = [
        ["Module", "Bit-Packed Structure", "Complexity"],
        ["pptx5-model", "TableFlags(u16) + BorderMask(u8)", "O(1) mask"],
        ["pptx5-query", "Prefix-sum binary cell culling", "O(log R + log C)"],
        ["pptx5-raster", "4x4 subpixel SWAR scanline", "Zero-unsafe"],
    ]
    for r, rvals in enumerate(l_rows):
        for c, val in enumerate(rvals):
            fg = (237, 125, 49) if r == 0 else (33, 33, 33)
            set_cell_text(t2.cell(r, c), val, size_pt=13, bold=(r == 0), rgb=fg)

    s1 = prs.slides.add_slide(blank)
    tm_sh = s1.shapes.add_table(3, 4, Inches(0.5), Inches(0.7), Inches(9.0), Inches(5.4))
    tm = tm_sh.table
    tprm = tm._tbl.tblPr
    tprm.clear()
    tprm.set("bandRow", "1")
    tprm.append(
        parse_xml(
            '<a:tableStyleId xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
            "{5940675A-B579-460E-94D1-54222C63F5DA}</a:tableStyleId>"
        )
    )
    tm.cell(0, 0).merge(tm.cell(0, 1))
    tm.cell(0, 0).fill.solid()
    tm.cell(0, 0).fill.fore_color.rgb = RGBColor(0xFF, 0xC0, 0x00)
    set_cell_text(
        tm.cell(0, 0),
        "Merged 2-Column Span",
        size_pt=15,
        bold=True,
        rgb=(0x21, 0x21, 0x21),
        align=PP_ALIGN.CENTER,
        anchor=MSO_ANCHOR.MIDDLE,
    )
    set_cell_text(tm.cell(0, 2), "Top-Left Cell", size_pt=13, rgb=(0x1F, 0x49, 0x7D))
    tm.cell(0, 3).fill.solid()
    tm.cell(0, 3).fill.fore_color.rgb = RGBColor(0xE3, 0xF2, 0xFD)
    set_cell_text(
        tm.cell(0, 3),
        "Centered Header",
        size_pt=13,
        bold=True,
        rgb=(0x0D, 0x47, 0xA1),
        align=PP_ALIGN.CENTER,
        anchor=MSO_ANCHOR.MIDDLE,
    )

    tm.cell(1, 0).merge(tm.cell(2, 0))
    tm.cell(1, 0).fill.solid()
    tm.cell(1, 0).fill.fore_color.rgb = RGBColor(0xA9, 0xD1, 0x8E)
    set_cell_text(
        tm.cell(1, 0),
        "2-Row Vertical Merge",
        size_pt=14,
        bold=True,
        rgb=(0x1B, 0x5E, 0x20),
        align=PP_ALIGN.CENTER,
        anchor=MSO_ANCHOR.MIDDLE,
    )
    set_cell_text(
        tm.cell(1, 1),
        "Bottom Aligned",
        size_pt=13,
        rgb=(0x33, 0x33, 0x33),
        align=PP_ALIGN.LEFT,
        anchor=MSO_ANCHOR.BOTTOM,
    )
    set_cell_text(
        tm.cell(1, 2),
        "Middle Center",
        size_pt=14,
        bold=True,
        rgb=(0x4A, 0x14, 0x8C),
        align=PP_ALIGN.CENTER,
        anchor=MSO_ANCHOR.MIDDLE,
    )
    tm.cell(1, 3).margin_left = Inches(0.35)
    tm.cell(1, 3).margin_top = Inches(0.25)
    set_cell_text(tm.cell(1, 3), "Custom Inset", size_pt=13, rgb=(0x21, 0x21, 0x21))

    tm.cell(2, 1).fill.solid()
    tm.cell(2, 1).fill.fore_color.rgb = RGBColor(0xFF, 0xEB, 0xEE)
    set_cell_text(
        tm.cell(2, 1),
        "Coral Fill",
        size_pt=13,
        bold=True,
        rgb=(0xB7, 0x1C, 0x1C),
        align=PP_ALIGN.CENTER,
        anchor=MSO_ANCHOR.MIDDLE,
    )
    tm.cell(2, 2).merge(tm.cell(2, 3))
    tm.cell(2, 2).fill.solid()
    tm.cell(2, 2).fill.fore_color.rgb = RGBColor(0xED, 0xE7, 0xF6)
    set_cell_text(
        tm.cell(2, 2),
        "Bottom-Right 2-Column Span",
        size_pt=14,
        bold=True,
        rgb=(0x31, 0x1B, 0x92),
        align=PP_ALIGN.RIGHT,
        anchor=MSO_ANCHOR.MIDDLE,
    )

    s2 = prs.slides.add_slide(blank)
    ta_sh = s2.shapes.add_table(3, 2, Inches(0.5), Inches(0.7), Inches(9.0), Inches(3.2))
    ta = ta_sh.table
    for r_idx, tr in enumerate(ta._tbl.tr_lst):
        if r_idx == 1:
            tr.set("h", "0")
    set_cell_text(ta.cell(0, 0), "Auto-Height Row Test", size_pt=14, bold=True, rgb=(255, 255, 255))
    set_cell_text(ta.cell(0, 1), "Dynamic Expansion Details", size_pt=14, bold=True, rgb=(255, 255, 255))
    ta.cell(1, 0).margin_top = Inches(0.22)
    ta.cell(1, 0).margin_bottom = Inches(0.22)
    set_cell_text(ta.cell(1, 0), "tr h=0 Row", size_pt=13, bold=True, rgb=(0x1F, 0x49, 0x7D))
    ta.cell(1, 1).margin_top = Inches(0.22)
    ta.cell(1, 1).margin_bottom = Inches(0.22)
    set_cell_text(
        ta.cell(1, 1),
        "Zero-height OOXML row expands automatically to fit multi-line wrapped cell paragraphs and vertical margins.",
        size_pt=13,
        rgb=(0x21, 0x21, 0x21),
    )
    set_cell_text(ta.cell(2, 0), "Footer Row", size_pt=13, rgb=(0x21, 0x21, 0x21))
    set_cell_text(ta.cell(2, 1), "Prefix-sum y-offsets updated downstream.", size_pt=13, rgb=(0x21, 0x21, 0x21))

    prs.save(str(deck_path))


def visible_slide_indices(deck_path: pathlib.Path):
    ns = {
        "p": "http://schemas.openxmlformats.org/presentationml/2006/main",
        "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    }
    with zipfile.ZipFile(deck_path) as z:
        pres = ET.fromstring(z.read("ppt/presentation.xml"))
        rels_xml = ET.fromstring(z.read("ppt/_rels/presentation.xml.rels"))
        rel_map = {el.attrib["Id"]: el.attrib["Target"].lstrip("/") for el in rels_xml}
        vis = []
        for idx, sld_id in enumerate(pres.findall("p:sldIdLst/p:sldId", ns)):
            rid = sld_id.attrib["{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"]
            target = rel_map[rid]
            if not target.startswith("ppt/"):
                target = "ppt/" + target
            sroot = ET.fromstring(z.read(target))
            if sroot.attrib.get("show", "1") not in ("0", "false"):
                vis.append(idx)
        return vis


def eval_pair(ref_png: pathlib.Path, our_png: pathlib.Path, preview_out: pathlib.Path = None):
    ref_raw = np.asarray(Image.open(ref_png).convert("RGB"), dtype=np.uint8)
    our_raw = np.asarray(Image.open(our_png).convert("RGB"), dtype=np.uint8)
    assert abs(ref_raw.shape[0] - our_raw.shape[0]) <= 2 and abs(ref_raw.shape[1] - our_raw.shape[1]) <= 2, (
        f"size mismatch {ref_raw.shape} vs {our_raw.shape}"
    )
    ch = min(ref_raw.shape[0], our_raw.shape[0])
    cw = min(ref_raw.shape[1], our_raw.shape[1])
    ref_u8 = ref_raw[:ch, :cw]
    our_u8 = our_raw[:ch, :cw]

    if preview_out is not None:
        side = np.concatenate([ref_u8, our_u8], axis=1)
        Image.fromarray(side, mode="RGB").save(preview_out)

    ref_i16 = ref_u8.astype(np.int16)
    our_i16 = our_u8.astype(np.int16)
    diff = np.abs(ref_i16 - our_i16)
    pixel_16lsb = float(np.mean(np.all(diff <= 16, axis=-1)) * 100.0)
    mae = float(np.mean(diff))

    padded_ref = np.pad(ref_i16, ((1, 1), (1, 1), (0, 0)), mode="edge")
    min_nb = np.full((ch, cw), 255, dtype=np.int16)
    for dy in range(3):
        for dx in range(3):
            nb_diff = np.max(np.abs(our_i16 - padded_ref[dy:dy + ch, dx:dx + cw]), axis=-1)
            min_nb = np.minimum(min_nb, nb_diff)
    reftest_pct = float(np.mean(min_nb <= 16) * 100.0)

    h8 = (ch // 8) * 8
    w8 = (cw // 8) * 8
    ref_luma = (
        np.mean(ref_u8[:h8, :w8].astype(np.float32), axis=-1)
        .reshape(h8 // 8, 8, w8 // 8, 8)
        .mean(axis=(1, 3))
    )
    our_luma = (
        np.mean(our_u8[:h8, :w8].astype(np.float32), axis=-1)
        .reshape(h8 // 8, 8, w8 // 8, 8)
        .mean(axis=(1, 3))
    )
    block_pct = float(np.mean(np.abs(ref_luma - our_luma) <= 14.0) * 100.0)

    return {
        "resolution": f"{cw}x{ch}",
        "reftest_1px_hint_16lsb_pct": round(reftest_pct, 3),
        "pixel_0px_16lsb_pct": round(pixel_16lsb, 3),
        "block_8x8_luma_parity_pct": round(block_pct, 3),
        "mae_rgb_255": round(mae, 3),
    }


def compare_selected_slides(
    cli_bin: pathlib.Path,
    deck_path: pathlib.Path,
    selected_slide_indices,
    tmp: pathlib.Path,
    tag: str,
    preview_dir: pathlib.Path,
):
    sub = tmp / tag
    sub.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["soffice", "--headless", "--convert-to", "pdf", "--outdir", str(sub), str(deck_path)],
        check=True,
        capture_output=True,
    )
    pdf_path = sub / (deck_path.stem + ".pdf")
    vis = visible_slide_indices(deck_path)
    rows = []

    for slide_idx in selected_slide_indices:
        pdf_page = vis.index(slide_idx) + 1
        ref_prefix = sub / f"lo_p{pdf_page}"
        subprocess.run(
            [
                "pdftoppm",
                "-png",
                "-r",
                "96",
                "-f",
                str(pdf_page),
                "-l",
                str(pdf_page),
                str(pdf_path),
                str(ref_prefix),
            ],
            check=True,
            capture_output=True,
        )
        ref_png = pathlib.Path(sorted(glob.glob(f"{ref_prefix}*.png"))[0])
        our_png = sub / f"our_s{slide_idx}.png"
        our_svg = sub / f"our_s{slide_idx}.svg"
        subprocess.run(
            [str(cli_bin), "render", str(deck_path), str(slide_idx), str(our_png), str(our_svg), "96"],
            check=True,
            capture_output=True,
        )
        metrics = eval_pair(
            ref_png,
            our_png,
            preview_dir / f"{tag}_slide{slide_idx}_side_by_side.png",
        )
        metrics["slide"] = slide_idx
        rows.append(metrics)
    return rows


def main() -> None:
    subprocess.run(
        ["cargo", "build", "--release", "--quiet", "--bin", "pptx5_cli"],
        cwd=str(ROOT),
        check=True,
    )
    cli_bin = ROOT / "target" / "release" / "pptx5_cli"
    preview_dir = ROOT / "target" / "parity_phase4_previews"
    preview_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        p4_deck = tmp / "phase4_table_smartart.pptx"
        build_phase4_reference_deck(p4_deck)
        p4_rows = compare_selected_slides(cli_bin, p4_deck, [0, 1, 2], tmp, "phase4_ref", preview_dir)

        objects_deck = ROOT / "tests" / "fixtures" / "upstream_samples" / "PPTX2HTML" / "objects.pptx"
        obj_rows = compare_selected_slides(cli_bin, objects_deck, [3, 16], tmp, "upstream_objects", preview_dir)

        tbl_cell_deck = ROOT / "tests" / "fixtures" / "upstream_samples" / "python-pptx" / "tbl-cell.pptx"
        tc_rows = compare_selected_slides(cli_bin, tbl_cell_deck, [0, 1, 2], tmp, "upstream_tbl_cell", preview_dir)

        stale_deck = (
            ROOT
            / "tests"
            / "fixtures"
            / "upstream_samples"
            / "pptx-renderer"
            / "docs__example__table-stale-frame__source.pptx"
        )
        stale_rows = compare_selected_slides(cli_bin, stale_deck, [0], tmp, "upstream_stale_frame", preview_dir)

        p4_avg = round(float(np.mean([r["reftest_1px_hint_16lsb_pct"] for r in p4_rows])), 3)
        p4_blk = round(float(np.mean([r["block_8x8_luma_parity_pct"] for r in p4_rows])), 3)

        report = {
            "phase4_reference_960x720": {
                "slides": p4_rows,
                "avg_reftest_1px_hint_16lsb_pct": p4_avg,
                "avg_block_8x8_luma_parity_pct": p4_blk,
            },
            "upstream_objects_1280x720": obj_rows,
            "upstream_python_pptx_tbl_cell": tc_rows,
            "upstream_table_stale_frame": stale_rows,
        }
        print(json.dumps(report, indent=2))

        assert p4_avg >= 95.0, f"Phase 4 reference reftest below 95%: {p4_avg}"
        assert obj_rows[0]["reftest_1px_hint_16lsb_pct"] >= 96.5, (
            f"objects.pptx Slide 4 tables parity regression: {obj_rows[0]}"
        )
        assert obj_rows[1]["reftest_1px_hint_16lsb_pct"] >= 98.5, (
            f"objects.pptx Slide 17 SmartArt parity regression: {obj_rows[1]}"
        )
        assert stale_rows[0]["reftest_1px_hint_16lsb_pct"] >= 95.0, (
            f"table-stale-frame parity regression: {stale_rows[0]}"
        )
        print("VISUAL_PARITY_PHASE4_TABLE_SMARTART=PASS")


if __name__ == "__main__":
    main()
