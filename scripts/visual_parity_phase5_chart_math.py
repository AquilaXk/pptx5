#!/usr/bin/env python3
"""Phase 5 Native ChartML (c:chartSpace / c:chart) & Office MathML (a14:m / m:oMath)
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
from pptx.chart.data import CategoryChartData, XyChartData
from pptx.enum.chart import XL_CHART_TYPE, XL_DATA_LABEL_POSITION, XL_LEGEND_POSITION
from pptx.oxml import parse_xml
from pptx.util import Inches, Pt

ROOT = pathlib.Path(__file__).resolve().parents[1]


def inject_txpr_10pt(chart_part) -> None:
    cs = chart_part._element
    cs.append(
        parse_xml(
            '<c:txPr xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" '
            'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
            "<a:bodyPr/><a:lstStyle/>"
            '<a:p><a:pPr><a:defRPr sz="1000"/></a:pPr><a:endParaRPr lang="en-US"/></a:p>'
            "</c:txPr>"
        )
    )


def add_omath_box(slide, left_in, top_in, width_in, height_in, omath_inner_xml: str) -> None:
    tb = slide.shapes.add_textbox(Inches(left_in), Inches(top_in), Inches(width_in), Inches(height_in))
    tx_body = tb._element.txBody
    tx_body.clear()
    tx_body.append(
        parse_xml(
            '<a:bodyPr xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
            'wrap="none" anchor="ctr"/>'
        )
    )
    tx_body.append(
        parse_xml('<a:lstStyle xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"/>')
    )
    p_xml = (
        '<a:p xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main" '
        'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">'
        '<a:pPr algn="ctr"/>'
        f"<a14:m><m:oMathPara><m:oMath>{omath_inner_xml}</m:oMath></m:oMathPara></a14:m>"
        "</a:p>"
    )
    tx_body.append(parse_xml(p_xml))


def mr(text: str, sz: int = 2400, plain: bool = False) -> str:
    rpr = '<m:rPr><m:sty m:val="p"/></m:rPr>' if plain else ""
    return f'<m:r>{rpr}<a:rPr sz="{sz}"/><m:t>{text}</m:t></m:r>'


def build_phase5_reference_deck(deck_path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    blank = prs.slide_layouts[6]

    s0 = prs.slides.add_slide(blank)
    c0_data = CategoryChartData()
    c0_data.categories = ["Q1", "Q2", "Q3", "Q4"]
    c0_data.add_series("North", (4.2, 2.8, 3.6, 4.5))
    c0_data.add_series("South", (2.4, 4.1, 1.9, 3.1))
    gf0 = s0.shapes.add_chart(
        XL_CHART_TYPE.COLUMN_CLUSTERED, Inches(0.4), Inches(0.8), Inches(4.4), Inches(5.4), c0_data
    )
    ch0 = gf0.chart
    ch0.has_title = True
    ch0.chart_title.text_frame.text = "Regional Revenue"
    ch0.chart_title.text_frame.paragraphs[0].runs[0].font.size = Pt(14)
    ch0.has_legend = True
    ch0.legend.position = XL_LEGEND_POSITION.BOTTOM
    ch0.legend.include_in_layout = False
    inject_txpr_10pt(ch0.part)

    p0_data = CategoryChartData()
    p0_data.categories = ["Alpha", "Beta", "Gamma", "Delta"]
    p0_data.add_series("Share", (45.0, 25.0, 20.0, 10.0))
    gf1 = s0.shapes.add_chart(
        XL_CHART_TYPE.PIE, Inches(5.1), Inches(0.8), Inches(4.5), Inches(5.4), p0_data
    )
    ch1 = gf1.chart
    ch1.has_title = True
    ch1.chart_title.text_frame.text = "Segment Share"
    ch1.chart_title.text_frame.paragraphs[0].runs[0].font.size = Pt(14)
    ch1.has_legend = True
    ch1.legend.position = XL_LEGEND_POSITION.RIGHT
    ch1.legend.include_in_layout = False
    ch1.plots[0].has_data_labels = True
    dl = ch1.plots[0].data_labels
    dl.show_percentage = True
    dl.show_value = False
    dl.position = XL_DATA_LABEL_POSITION.INSIDE_END
    inject_txpr_10pt(ch1.part)

    s1 = prs.slides.add_slide(blank)
    l_data = CategoryChartData()
    l_data.categories = ["Q1", "Q2", "Q3", "Q4"]
    l_data.add_series("Throughput", (10.0, 14.0, 9.0, 17.0))
    l_data.add_series("Baseline", (7.0, 8.0, 11.0, 9.0))
    gf2 = s1.shapes.add_chart(
        XL_CHART_TYPE.LINE_MARKERS, Inches(0.4), Inches(0.8), Inches(4.4), Inches(5.4), l_data
    )
    ch2 = gf2.chart
    ch2.has_title = True
    ch2.chart_title.text_frame.text = "Throughput Trend"
    ch2.chart_title.text_frame.paragraphs[0].runs[0].font.size = Pt(14)
    ch2.has_legend = True
    ch2.legend.position = XL_LEGEND_POSITION.BOTTOM
    ch2.legend.include_in_layout = False
    for ser in ch2.series:
        ser.smooth = True
    inject_txpr_10pt(ch2.part)

    xy_data = XyChartData()
    xy_ser = xy_data.add_series("Samples")
    for x, y in [(1.0, 2.1), (2.0, 4.3), (3.5, 3.2), (5.0, 6.1), (7.0, 7.2)]:
        xy_ser.add_data_point(x, y)
    gf3 = s1.shapes.add_chart(
        XL_CHART_TYPE.XY_SCATTER, Inches(5.1), Inches(0.8), Inches(4.5), Inches(5.4), xy_data
    )
    ch3 = gf3.chart
    ch3.has_title = True
    ch3.chart_title.text_frame.text = "Scatter OLS Fit"
    ch3.chart_title.text_frame.paragraphs[0].runs[0].font.size = Pt(14)
    ch3.has_legend = True
    ch3.legend.position = XL_LEGEND_POSITION.BOTTOM
    ch3.legend.include_in_layout = False
    ser_xml = ch3.plots[0].series[0]._element
    ser_xml.append(
        parse_xml(
            '<c:trendline xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart">'
            '<c:trendlineType val="linear"/>'
            "</c:trendline>"
        )
    )
    inject_txpr_10pt(ch3.part)

    s2 = prs.slides.add_slide(blank)
    quad_xml = (
        mr("x")
        + mr("=", plain=True)
        + "<m:f>"
        + "<m:num>"
        + mr("-", plain=True)
        + mr("b")
        + mr("±", plain=True)
        + '<m:rad><m:radPr><m:degHide m:val="1"/></m:radPr><m:deg/>'
        + "<m:e>"
        + f"<m:sSup><m:e>{mr('b')}</m:e><m:sup>{mr('2', plain=True)}</m:sup></m:sSup>"
        + mr("-", plain=True)
        + mr("4", plain=True)
        + mr("ac")
        + "</m:e></m:rad>"
        + "</m:num>"
        + f"<m:den>{mr('2', plain=True)}{mr('a')}</m:den>"
        + "</m:f>"
    )
    add_omath_box(s2, 2.8, 0.7, 4.4, 1.35, quad_xml)

    integ_xml = (
        '<m:nary><m:naryPr><m:chr m:val="∫"/><m:limLoc m:val="subSup"/></m:naryPr>'
        f"<m:sub>{mr('0', plain=True)}</m:sub>"
        f"<m:sup>{mr('∞', plain=True)}</m:sup>"
        "<m:e>"
        f"<m:sSup><m:e>{mr('e')}</m:e>"
        f"<m:sup>{mr('-', plain=True)}<m:sSup><m:e>{mr('x')}</m:e><m:sup>{mr('2', plain=True)}</m:sup></m:sSup></m:sup></m:sSup>"
        f"{mr('dx')}"
        "</m:e></m:nary>"
        + mr("=", plain=True)
        + "<m:f>"
        + f'<m:num><m:rad><m:radPr><m:degHide m:val="1"/></m:radPr><m:deg/><m:e>{mr("π")}</m:e></m:rad></m:num>'
        + f"<m:den>{mr('2', plain=True)}</m:den>"
        + "</m:f>"
    )
    add_omath_box(s2, 2.7, 2.65, 4.6, 1.45, integ_xml)

    mat_xml = (
        mr("M")
        + mr("=", plain=True)
        + '<m:d><m:dPr><m:begChr m:val="["/><m:endChr m:val="]"/></m:dPr><m:e>'
        + "<m:m>"
        + f"<m:mr><m:e>{mr('a')}</m:e><m:e>{mr('b')}</m:e></m:mr>"
        + f"<m:mr><m:e>{mr('c')}</m:e><m:e>{mr('d')}</m:e></m:mr>"
        + "</m:m>"
        + "</m:e></m:d>"
    )
    add_omath_box(s2, 3.3, 4.75, 3.4, 1.45, mat_xml)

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
    preview_dir = ROOT / "target" / "parity_phase5_previews"
    preview_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        p5_deck = tmp / "phase5_chart_math.pptx"
        build_phase5_reference_deck(p5_deck)
        p5_rows = compare_selected_slides(cli_bin, p5_deck, [0, 1, 2], tmp, "phase5_ref", preview_dir)

        objects_deck = ROOT / "tests" / "fixtures" / "upstream_samples" / "PPTX2HTML" / "objects.pptx"
        obj_rows = compare_selected_slides(cli_bin, objects_deck, [4, 5], tmp, "upstream_objects_charts", preview_dir)

        cht_deck = ROOT / "tests" / "fixtures" / "upstream_samples" / "python-pptx" / "cht-charts.pptx"
        cht_rows = compare_selected_slides(cli_bin, cht_deck, [0], tmp, "upstream_cht_charts", preview_dir)

        p5_avg = round(float(np.mean([r["reftest_1px_hint_16lsb_pct"] for r in p5_rows])), 3)
        p5_blk = round(float(np.mean([r["block_8x8_luma_parity_pct"] for r in p5_rows])), 3)

        report = {
            "phase5_reference_960x720": {
                "slides": p5_rows,
                "avg_reftest_1px_hint_16lsb_pct": p5_avg,
                "avg_block_8x8_luma_parity_pct": p5_blk,
            },
            "upstream_objects_charts_1280x720": obj_rows,
            "upstream_python_pptx_cht_charts_960x720": cht_rows,
        }
        print(json.dumps(report, indent=2))

        assert p5_avg >= 94.0, f"Phase 5 reference reftest below 94%: {p5_avg}"
        assert p5_rows[2]["reftest_1px_hint_16lsb_pct"] >= 97.0, (
            f"Office MathML slide parity regression: {p5_rows[2]}"
        )
        assert obj_rows[0]["reftest_1px_hint_16lsb_pct"] >= 92.5, (
            f"objects.pptx Slide 5 charts parity regression: {obj_rows[0]}"
        )
        assert obj_rows[1]["reftest_1px_hint_16lsb_pct"] >= 92.5, (
            f"objects.pptx Slide 6 charts parity regression: {obj_rows[1]}"
        )
        assert cht_rows[0]["reftest_1px_hint_16lsb_pct"] >= 94.5, (
            f"cht-charts.pptx parity regression: {cht_rows[0]}"
        )
        print("VISUAL_PARITY_PHASE5_CHART_MATH=PASS")


if __name__ == "__main__":
    main()
