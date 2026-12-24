#!/usr/bin/env python3
"""Phase 3 Rich Text & Vector Glyph 960x720 / 1280x720 Pixel-Parity Oracle comparing
pptx5-raster against LibreOffice Impress headless + pdftoppm 96 DPI."""

import json
import pathlib
import subprocess
import tempfile
import numpy as np
from PIL import Image
from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.enum.shapes import MSO_SHAPE
from pptx.enum.text import MSO_ANCHOR, PP_ALIGN
from pptx.oxml import parse_xml
from pptx.util import Inches, Pt

ROOT = pathlib.Path(__file__).resolve().parents[1]


def add_card(slide, x_in, y_in, w_in, h_in, bg_rgb):
    sh = slide.shapes.add_shape(
        MSO_SHAPE.RECTANGLE, Inches(x_in), Inches(y_in), Inches(w_in), Inches(h_in)
    )
    sh.fill.solid()
    sh.fill.fore_color.rgb = RGBColor(*bg_rgb)
    sh.line.fill.background()
    sh.shadow.inherit = False
    tf = sh.text_frame
    tf.word_wrap = True
    tf.margin_left = Inches(0.15)
    tf.margin_right = Inches(0.15)
    tf.margin_top = Inches(0.10)
    tf.margin_bottom = Inches(0.10)
    return sh, tf


def build_phase3_text_deck(deck_path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    blank = prs.slide_layouts[6]

    s0 = prs.slides.add_slide(blank)
    _, tf0 = add_card(s0, 0.5, 0.5, 9.0, 1.5, (0xEE, 0xF4, 0xFB))
    p0 = tf0.paragraphs[0]
    r0 = p0.add_run()
    r0.text = "Phase 3 Vector Typography Engine"
    r0.font.name = "Calibri"
    r0.font.size = Pt(36)
    r0.font.bold = True
    r0.font.color.rgb = RGBColor(0x1F, 0x49, 0x7D)

    _, tf1 = add_card(s0, 0.5, 2.4, 9.0, 2.0, (0xFA, 0xFA, 0xFA))
    p1 = tf1.paragraphs[0]
    runs_spec = [
        ("Bold Red ", 24, True, False, False, (0xC0, 0x50, 0x4D)),
        ("Regular Dark ", 24, False, False, False, (0x21, 0x21, 0x21)),
        ("Italic Blue ", 24, False, True, False, (0x1E, 0x88, 0xE5)),
        ("Underlined Green", 24, False, False, True, (0x2E, 0x7D, 0x32)),
    ]
    for txt, sz, b, it, u, col in runs_spec:
        r = p1.add_run()
        r.text = txt
        r.font.name = "Calibri"
        r.font.size = Pt(sz)
        r.font.bold = b
        r.font.italic = it
        r.font.underline = u
        r.font.color.rgb = RGBColor(*col)

    p2 = tf1.add_paragraph()
    p2.space_before = Pt(10)
    r_st = p2.add_run()
    r_st.text = "Strikethrough & Highlighted Metrics 2026"
    r_st.font.name = "Arial"
    r_st.font.size = Pt(22)
    r_st.font.color.rgb = RGBColor(0x4A, 0x14, 0x8C)
    r_st._r.get_or_add_rPr().set("strike", "sngStrike")

    _, tf2 = add_card(s0, 0.5, 4.8, 9.0, 2.0, (0xF1, 0xF8, 0xE9))
    ps = tf2.paragraphs[0]
    for txt, sz, bl in [("Formula: H", 26, None), ("2", 26, "-25000"), ("O + X", 26, None), ("2", 26, "30000")]:
        r = ps.add_run()
        r.text = txt
        r.font.name = "Arial"
        r.font.size = Pt(sz)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x1B, 0x5E, 0x20)
        if bl is not None:
            r._r.get_or_add_rPr().set("baseline", bl)

    s1 = prs.slides.add_slide(blank)
    configs = [
        (0.5, 0.5, 4.2, 2.8, (0xE3, 0xF2, 0xFD), PP_ALIGN.LEFT, MSO_ANCHOR.TOP, "Top-Left Aligned Box\nClean wrapping across multiple words"),
        (5.3, 0.5, 4.2, 2.8, (0xFC, 0xE4, 0xEC), PP_ALIGN.CENTER, MSO_ANCHOR.MIDDLE, "Middle-Center Box\nBalanced Axis"),
        (0.5, 3.9, 4.2, 2.9, (0xE8, 0xF5, 0xE9), PP_ALIGN.RIGHT, MSO_ANCHOR.BOTTOM, "Bottom-Right Box\nExact Right Margin"),
        (5.3, 3.9, 4.2, 2.9, (0xFF, 0xF3, 0xE0), PP_ALIGN.LEFT, MSO_ANCHOR.TOP, "Line Spacing 135% checks vertical rhythm across wrapped lines inside a constrained card width."),
    ]
    for idx, (x, y, w, h, bg, algn, anc, text) in enumerate(configs):
        _, tf = add_card(s1, x, y, w, h, bg)
        tf.vertical_anchor = anc
        lines = text.split("\n")
        for li, line_s in enumerate(lines):
            p = tf.paragraphs[0] if li == 0 else tf.add_paragraph()
            p.alignment = algn
            if idx == 3:
                p.line_spacing = 1.35
            r = p.add_run()
            r.text = line_s
            r.font.name = "Calibri"
            r.font.size = Pt(22)
            r.font.bold = (li == 0)
            r.font.color.rgb = RGBColor(0x1A, 0x23, 0x7E)

    s2 = prs.slides.add_slide(blank)
    sh_b, _ = add_card(s2, 0.5, 0.5, 4.3, 6.3, (0xF5, 0xF5, 0xF5))
    tx_b = parse_xml(
        '<p:txBody xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        '<a:bodyPr lIns="137160" tIns="137160" rIns="137160" bIns="137160" wrap="square"/>'
        '<a:lstStyle/>'
        '<a:p><a:pPr marL="274320" indent="-274320"><a:buChar char="&#x2022;"/></a:pPr>'
        '<a:r><a:rPr sz="2200" b="1"><a:solidFill><a:srgbClr val="1F497D"/></a:solidFill><a:latin typeface="Calibri"/></a:rPr><a:t>Primary Bullet Item</a:t></a:r></a:p>'
        '<a:p><a:pPr lvl="1" marL="548640" indent="-274320"><a:buChar char="&#x25AA;"/></a:pPr>'
        '<a:r><a:rPr sz="2000"><a:solidFill><a:srgbClr val="333333"/></a:solidFill><a:latin typeface="Calibri"/></a:rPr><a:t>Nested Square Sub-Item</a:t></a:r></a:p>'
        '<a:p><a:pPr marL="320040" indent="-320040"><a:spcBef><a:spcPts val="1200"/></a:spcBef><a:buAutoNum type="arabicPeriod" startAt="1"/></a:pPr>'
        '<a:r><a:rPr sz="2200"><a:solidFill><a:srgbClr val="B71C1C"/></a:solidFill><a:latin typeface="Calibri"/></a:rPr><a:t>First Numbered Step</a:t></a:r></a:p>'
        '<a:p><a:pPr marL="320040" indent="-320040"><a:buAutoNum type="arabicPeriod" startAt="1"/></a:pPr>'
        '<a:r><a:rPr sz="2200"><a:solidFill><a:srgbClr val="B71C1C"/></a:solidFill><a:latin typeface="Calibri"/></a:rPr><a:t>Second Numbered Step</a:t></a:r></a:p>'
        '<a:p><a:pPr marL="365760" indent="-365760"><a:spcBef><a:spcPts val="1200"/></a:spcBef><a:buAutoNum type="romanUcPeriod" startAt="1"/></a:pPr>'
        '<a:r><a:rPr sz="2100" b="1"><a:solidFill><a:srgbClr val="004D40"/></a:solidFill><a:latin typeface="Calibri"/></a:rPr><a:t>Roman Section One</a:t></a:r></a:p>'
        '</p:txBody>'
    )
    sh_b._element.replace(sh_b._element.txBody, tx_b)

    _, tf_kr = add_card(s2, 5.2, 0.5, 4.3, 6.3, (0xED, 0xE7, 0xF6))
    p_kr0 = tf_kr.paragraphs[0]
    r_kr0 = p_kr0.add_run()
    r_kr0.text = "Korean + English Layout"
    r_kr0.font.name = "Arial"
    r_kr0.font.size = Pt(24)
    r_kr0.font.bold = True
    r_kr0.font.color.rgb = RGBColor(0x31, 0x1B, 0x92)

    p_kr1 = tf_kr.add_paragraph()
    p_kr1.space_before = Pt(12)
    r_kr1 = p_kr1.add_run()
    r_kr1.text = "클린룸 Rust 엔진은 한글 음절과 영문 단어 경계를 정확히 계산하여 줄바꿈을 수행합니다."
    r_kr1.font.name = "Droid Sans Fallback"
    r_kr1.font.size = Pt(20)
    r_kr1.font.color.rgb = RGBColor(0x21, 0x21, 0x21)

    prs.save(str(deck_path))


def compare_deck(cli_bin: pathlib.Path, deck_path: pathlib.Path, slide_count: int, tmp: pathlib.Path, tag: str, preview_dir: pathlib.Path):
    subprocess.run(
        ["libreoffice", "--headless", "--convert-to", "pdf", "--outdir", str(tmp), str(deck_path)],
        check=True,
        capture_output=True,
    )
    pdf_path = tmp / (deck_path.stem + ".pdf")
    ref_prefix = tmp / f"lo_{tag}"
    subprocess.run(
        ["pdftoppm", "-png", "-r", "96", str(pdf_path), str(ref_prefix)],
        check=True,
        capture_output=True,
    )

    rows = []
    for idx in range(slide_count):
        ref_png = tmp / f"lo_{tag}-{idx + 1}.png"
        our_png = tmp / f"our_{tag}_{idx}.png"
        our_svg = tmp / f"our_{tag}_{idx}.svg"
        subprocess.run(
            [str(cli_bin), "render", str(deck_path), str(idx), str(our_png), str(our_svg), "96"],
            check=True,
            capture_output=True,
        )
        ref_raw = np.asarray(Image.open(ref_png).convert("RGB"), dtype=np.uint8)
        our_raw = np.asarray(Image.open(our_png).convert("RGB"), dtype=np.uint8)
        assert abs(ref_raw.shape[0] - our_raw.shape[0]) <= 1 and abs(ref_raw.shape[1] - our_raw.shape[1]) <= 1, (
            f"size mismatch {ref_raw.shape} vs {our_raw.shape}"
        )
        ch = min(ref_raw.shape[0], our_raw.shape[0])
        cw = min(ref_raw.shape[1], our_raw.shape[1])
        ref_u8 = ref_raw[:ch, :cw]
        our_u8 = our_raw[:ch, :cw]

        if idx < 3:
            side = np.concatenate([ref_u8, our_u8], axis=1)
            Image.fromarray(side, mode="RGB").save(preview_dir / f"{tag}_slide{idx}_side_by_side.png")

        ref_i16 = ref_u8.astype(np.int16)
        our_i16 = our_u8.astype(np.int16)
        diff = np.abs(ref_i16 - our_i16)
        pixel_16lsb = float(np.mean(np.all(diff <= 16, axis=-1)) * 100.0)
        mae = float(np.mean(diff))

        padded_ref = np.pad(ref_i16, ((1, 1), (1, 1), (0, 0)), mode="edge")
        min_nb_maxch = np.full((ch, cw), 255, dtype=np.int16)
        for dy in range(3):
            for dx in range(3):
                nb_diff = np.max(np.abs(our_i16 - padded_ref[dy:dy + ch, dx:dx + cw]), axis=-1)
                min_nb_maxch = np.minimum(min_nb_maxch, nb_diff)
        reftest_1px_hint_pct = float(np.mean(min_nb_maxch <= 16) * 100.0)

        h8 = (ch // 8) * 8
        w8 = (cw // 8) * 8
        ref_luma = np.mean(ref_u8[:h8, :w8].astype(np.float32), axis=-1).reshape(h8 // 8, 8, w8 // 8, 8).mean(axis=(1, 3))
        our_luma = np.mean(our_u8[:h8, :w8].astype(np.float32), axis=-1).reshape(h8 // 8, 8, w8 // 8, 8).mean(axis=(1, 3))
        block_match_pct = float(np.mean(np.abs(ref_luma - our_luma) <= 14.0) * 100.0)

        ref_dark = np.min(ref_u8, axis=-1) < 150
        our_dark = np.min(our_u8, axis=-1) < 150
        rows.append(
            {
                "slide": idx,
                "resolution": f"{cw}x{ch}",
                "reftest_1px_hint_16lsb_pct": round(reftest_1px_hint_pct, 3),
                "pixel_0px_16lsb_pct": round(pixel_16lsb, 3),
                "block_8x8_luma_parity_pct": round(block_match_pct, 3),
                "mae_rgb_255": round(mae, 3),
                "ref_ink_px": int(np.sum(ref_dark)),
                "our_ink_px": int(np.sum(our_dark)),
            }
        )
    return rows


def main() -> None:
    subprocess.run(
        ["cargo", "build", "--release", "--quiet", "--bin", "pptx5_cli"],
        cwd=str(ROOT),
        check=True,
    )
    cli_bin = ROOT / "target" / "release" / "pptx5_cli"
    preview_dir = pathlib.Path("/working_dir/c_7ee7e54b3e77558c/artifacts/file_generation/ttl=63d/intermediate/parity_previews")
    preview_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        p3_deck = tmp / "phase3_text_parity.pptx"
        build_phase3_text_deck(p3_deck)
        p3_rows = compare_deck(cli_bin, p3_deck, 3, tmp, "p3", preview_dir)

        upstream_text = ROOT / "tests" / "fixtures" / "upstream_samples" / "PPTX2HTML" / "text.pptx"
        up_rows = compare_deck(cli_bin, upstream_text, 8, tmp, "upstream_text", preview_dir)

        avg_px16 = sum(r["reftest_1px_hint_16lsb_pct"] for r in p3_rows) / len(p3_rows)
        avg_blk8 = sum(r["block_8x8_luma_parity_pct"] for r in p3_rows) / len(p3_rows)
        avg_mae = sum(r["mae_rgb_255"] for r in p3_rows) / len(p3_rows)

        up_avg_px16 = sum(r["reftest_1px_hint_16lsb_pct"] for r in up_rows) / len(up_rows)
        up_avg_blk8 = sum(r["block_8x8_luma_parity_pct"] for r in up_rows) / len(up_rows)
        up_avg_mae = sum(r["mae_rgb_255"] for r in up_rows) / len(up_rows)

        summary = {
            "phase3_reference_deck": p3_rows,
            "avg_reftest_1px_hint_16lsb_pct": round(avg_px16, 3),
            "avg_block_8x8_luma_parity_pct": round(avg_blk8, 3),
            "avg_mae_rgb_255": round(avg_mae, 3),
            "upstream_text_pptx_8_slides": up_rows,
            "upstream_text_avg_reftest_1px_hint_16lsb_pct": round(up_avg_px16, 3),
            "upstream_text_avg_block_8x8_luma_parity_pct": round(up_avg_blk8, 3),
            "upstream_text_avg_mae_rgb_255": round(up_avg_mae, 3),
        }
        print(json.dumps(summary, indent=2))
        assert avg_px16 >= 97.0, f"phase3 pixel 16lsb parity too low: {avg_px16}%"
        assert avg_blk8 >= 95.0, f"phase3 block luma parity too low: {avg_blk8}%"
        assert up_avg_px16 >= 93.0, f"upstream text.pptx pixel parity too low: {up_avg_px16}%"
        print("PHASE3_TEXT_VISUAL_PARITY=PASS")


if __name__ == "__main__":
    main()
