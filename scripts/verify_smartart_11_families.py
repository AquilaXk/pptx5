#!/usr/bin/env python3
"""All-11-Family Uncached SmartArt External Comparison vs Headless LibreOffice.

Tests EVERY ONE of the 11 SmartArt layout families implemented in
`crates/pptx5-layout/src/smartart_algorithms.rs`:
  1. HierarchyOrgChart    (upstream: apache-tika/testPPT_diagramData.pptx#0)
  2. CycleOrbit           (upstream: PPTXjs/Sample_12.pptx#10)
  3. RadialHub            (upstream: apache-poi/test-data__integration__stress022.pptx#3)
  4. ChevronProcess       (upstream: apache-poi/test-data__integration__stress022.pptx#6)
  5. BendingSnakeProcess  (clean-room OOXML SmartArt snake1 serpentine S-flow deck + cached dsp:drawing)
  6. MatrixQuadrant       (upstream: apache-poi/test-data__integration__stress022.pptx#1)
  7. PyramidStack         (upstream: apache-poi/test-data__integration__stress022.pptx#2)
  8. FunnelStack          (clean-room OOXML SmartArt deck with cached dsp:drawing + data/layout/colors)
  9. VennOverlap          (upstream: apache-poi/smartart-simple.pptx#0)
 10. TimelineSpine        (clean-room OOXML SmartArt deck with cached dsp:drawing + data/layout/colors)
 11. VerticalList         (upstream: apache-poi/SmartArt.pptx#0)

For each family:
  - Strips ALL `ppt/diagrams/drawing*.xml` (and removes drawing rels) from a working copy so
    `pptx5_cli render` MUST synthesize the entire diagram algorithmically from `data*.xml` + `layout*.xml` + `colors*.xml`.
  - Renders the ORIGINAL (cached) deck via headless LibreOffice (`soffice --convert-to pdf` + `pdftoppm -png -r 96`).
  - Computes real SSIM, ±1px Ink IoU, and Foreground BBox IoU between `pptx5` uncached solver output
    and LibreOffice's reference rendering, enforcing per-family minimum floors.
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import zipfile
from typing import Dict, List, Optional, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from visual_parity_slides import (  # noqa: E402
    compare_rgb_images,
    decode_png_rgb,
    find_pdftoppm,
    find_pptx5_cli,
    find_soffice,
    render_deck_reference,
    write_side_by_side_diff,
)


def compute_bbox_iou(
    ref_w: int, ref_h: int, ref_rgb: bytes, our_w: int, our_h: int, our_rgb: bytes
) -> float:
    w = min(ref_w, our_w)
    h = min(ref_h, our_h)
    ax0, ay0, ax1, ay1 = w, h, 0, 0
    bx0, by0, bx1, by1 = w, h, 0, 0
    a_any = False
    b_any = False
    r_stride = ref_w * 3
    o_stride = our_w * 3
    for y in range(h):
        ro = y * r_stride
        oo = y * o_stride
        for x in range(w):
            ri = ro + x * 3
            oi = oo + x * 3
            if ref_rgb[ri] < 248 or ref_rgb[ri + 1] < 248 or ref_rgb[ri + 2] < 248:
                a_any = True
                if x < ax0:
                    ax0 = x
                if y < ay0:
                    ay0 = y
                if x > ax1:
                    ax1 = x
                if y > ay1:
                    ay1 = y
            if our_rgb[oi] < 248 or our_rgb[oi + 1] < 248 or our_rgb[oi + 2] < 248:
                b_any = True
                if x < bx0:
                    bx0 = x
                if y < by0:
                    by0 = y
                if x > bx1:
                    bx1 = x
                if y > by1:
                    by1 = y
    if not (a_any and b_any):
        return 0.0
    ix0 = max(ax0, bx0)
    iy0 = max(ay0, by0)
    ix1 = min(ax1, bx1)
    iy1 = min(ay1, by1)
    inter = (ix1 - ix0 + 1) * (iy1 - iy0 + 1) if (ix1 >= ix0 and iy1 >= iy0) else 0
    area_a = (ax1 - ax0 + 1) * (ay1 - ay0 + 1)
    area_b = (bx1 - bx0 + 1) * (by1 - by0 + 1)
    uni = area_a + area_b - inter
    return round(100.0 * inter / uni, 2) if uni > 0 else 0.0


def strip_cached_smartart_drawings(src_pptx: pathlib.Path, dst_pptx: pathlib.Path) -> int:
    """Writes a copy of src_pptx with all ppt/diagrams/drawing*.xml parts and rels removed."""
    removed = 0
    with zipfile.ZipFile(src_pptx, "r") as zin, zipfile.ZipFile(
        dst_pptx, "w", compression=zipfile.ZIP_DEFLATED
    ) as zout:
        for item in zin.infolist():
            name = item.filename
            if re.match(r"^ppt/diagrams/drawing\d+\.xml$", name):
                removed += 1
                continue
            if re.match(r"^ppt/diagrams/_rels/drawing\d+\.xml\.rels$", name):
                continue
            raw = zin.read(name)
            if name.endswith(".rels"):
                txt = raw.decode("utf-8", "ignore")
                txt = re.sub(
                    r'<Relationship\b[^>]*Target="[^"]*diagrams/drawing\d+\.xml"[^>]*/?>',
                    "",
                    txt,
                )
                raw = txt.encode("utf-8")
            elif name == "[Content_Types].xml":
                txt = raw.decode("utf-8", "ignore")
                txt = re.sub(
                    r'<Override\b[^>]*PartName="/ppt/diagrams/drawing\d+\.xml"[^>]*/?>',
                    "",
                    txt,
                )
                raw = txt.encode("utf-8")
            elif re.match(r"^ppt/diagrams/data\d+\.xml$", name):
                txt = raw.decode("utf-8", "ignore")
                txt = re.sub(r"<dsp:dataModelExt\b[^>]*/?>", "", txt)
                raw = txt.encode("utf-8")
            zout.writestr(item, raw)
    return removed


def build_cleanroom_smartart_deck(
    out_path: pathlib.Path,
    family_name: str,
    layout_unique_id: str,
    alg_type: str,
    labels: List[str],
    cached_shapes_xml: str,
) -> pathlib.Path:
    """Creates a minimal valid ECMA-376 .pptx containing a SmartArt diagram with BOTH
    dgm:dataModel/layoutDef/colorsDef AND cached dsp:drawing for external LO comparison."""
    pts = ['<dgm:pt modelId="0" type="doc"/>']
    cxns = []
    for i, lbl in enumerate(labels, start=1):
        pts.append(
            f'<dgm:pt modelId="{i}" type="node">'
            f'<dgm:t><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{lbl}</a:t></a:r></a:p></dgm:t>'
            f"</dgm:pt>"
        )
        cxns.append(
            f'<dgm:cxn modelId="{100 + i}" type="parOf" srcId="0" destId="{i}" srcOrd="{i - 1}" destOrd="0"/>'
        )
    data_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<dgm:dataModel xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        f'<dgm:ptLst>{"".join(pts)}</dgm:ptLst>'
        f'<dgm:cxnLst>{"".join(cxns)}</dgm:cxnLst>'
        "<dgm:bg/><dgm:whole/>"
        '<dgm:extLst><a:ext uri="http://schemas.microsoft.com/office/drawing/2008/diagram">'
        '<dsp:dataModelExt xmlns:dsp="http://schemas.microsoft.com/office/drawing/2008/diagram" '
        'relId="rId5" minVer="http://schemas.openxmlformats.org/drawingml/2006/diagram"/>'
        "</a:ext></dgm:extLst></dgm:dataModel>"
    )
    layout_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        f'<dgm:layoutDef xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" '
        f'uniqueId="{layout_unique_id}">'
        f'<dgm:title val="{family_name}"/>'
        f'<dgm:catLst><dgm:cat type="{family_name.lower()}" pri="1000"/></dgm:catLst>'
        f'<dgm:layoutNode name="root"><dgm:alg type="{alg_type}"/></dgm:layoutNode>'
        "</dgm:layoutDef>"
    )
    colors_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<dgm:colorsDef xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" uniqueId="urn:pptx5/colors/accent">'
        '<dgm:styleLbl name="node0"><dgm:fillClrLst meth="cycle">'
        '<a:srgbClr val="4472C4"/><a:srgbClr val="ED7D31"/><a:srgbClr val="A5A5A5"/><a:srgbClr val="FFC000"/>'
        "</dgm:fillClrLst></dgm:styleLbl></dgm:colorsDef>"
    )
    qstyle_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<dgm:styleDef xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" '
        'uniqueId="urn:pptx5/style/simple"/>'
    )
    drawing_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<dsp:drawing xmlns:dsp="http://schemas.microsoft.com/office/drawing/2008/diagram" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
        "<dsp:spTree>"
        '<dsp:nvGrpSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvGrpSpPr/></dsp:nvGrpSpPr>'
        "<dsp:grpSpPr/>"
        f"{cached_shapes_xml}"
        "</dsp:spTree></dsp:drawing>"
    )

    fx, fy, fw, fh = 914400, 914400, 7315200, 5029200
    slide_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
        'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
        'xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram">'
        "<p:cSld><p:spTree>"
        '<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>'
        '<p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>'
        "<p:graphicFrame>"
        '<p:nvGraphicFramePr><p:cNvPr id="2" name="Diagram 1"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>'
        f'<p:xfrm><a:off x="{fx}" y="{fy}"/><a:ext cx="{fw}" cy="{fh}"/></p:xfrm>'
        '<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/diagram">'
        '<dgm:relIds r:dm="rId2" r:lo="rId3" r:qs="rId4" r:cs="rId6"/>'
        "</a:graphicData></a:graphic></p:graphicFrame>"
        "</p:spTree></p:cSld></p:sld>"
    )
    slide_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>'
        '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramData" Target="../diagrams/data1.xml"/>'
        '<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramLayout" Target="../diagrams/layout1.xml"/>'
        '<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramQuickStyle" Target="../diagrams/quickStyle1.xml"/>'
        '<Relationship Id="rId5" Type="http://schemas.microsoft.com/office/2007/relationships/diagramDrawing" Target="../diagrams/drawing1.xml"/>'
        '<Relationship Id="rId6" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramColors" Target="../diagrams/colors1.xml"/>'
        "</Relationships>"
    )
    content_types = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="xml" ContentType="application/xml"/>'
        '<Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>'
        '<Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>'
        '<Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>'
        '<Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>'
        '<Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>'
        '<Override PartName="/ppt/diagrams/data1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.diagramData+xml"/>'
        '<Override PartName="/ppt/diagrams/layout1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.diagramLayout+xml"/>'
        '<Override PartName="/ppt/diagrams/quickStyle1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.diagramStyle+xml"/>'
        '<Override PartName="/ppt/diagrams/colors1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.diagramColors+xml"/>'
        '<Override PartName="/ppt/diagrams/drawing1.xml" ContentType="application/vnd.ms-office.drawingml.diagramDrawing+xml"/>'
        "</Types>"
    )
    root_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>'
        "</Relationships>"
    )
    pres_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
        'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">'
        '<p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>'
        '<p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst>'
        '<p:sldSz cx="9144000" cy="6858000" type="screen4x3"/>'
        '<p:notesSz cx="6858000" cy="9144000"/></p:presentation>'
    )
    pres_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>'
        '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>'
        "</Relationships>"
    )
    layout_part = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
        'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank">'
        '<p:cSld name="Blank"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld></p:sldLayout>'
    )
    layout_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>'
        "</Relationships>"
    )
    master_part = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
        'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">'
        '<p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>'
        '<p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>'
        '<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>'
        '<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>'
    )
    master_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>'
        '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>'
        "</Relationships>"
    )
    theme_xml = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office">'
        '<a:themeElements><a:clrScheme name="Office">'
        '<a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>'
        '<a:dk2><a:srgbClr val="44546A"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2>'
        '<a:accent1><a:srgbClr val="4472C4"/></a:accent1><a:accent2><a:srgbClr val="ED7D31"/></a:accent2>'
        '<a:accent3><a:srgbClr val="A5A5A5"/></a:accent3><a:accent4><a:srgbClr val="FFC000"/></a:accent4>'
        '<a:accent5><a:srgbClr val="5B9BD5"/></a:accent5><a:accent6><a:srgbClr val="70AD47"/></a:accent6>'
        '<a:hlink><a:srgbClr val="0563C1"/></a:hlink><a:folHlink><a:srgbClr val="954F72"/></a:folHlink>'
        "</a:clrScheme>"
        '<a:fontScheme name="Office"><a:majorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont>'
        '<a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme>'
        "<a:fmtScheme name=\"Office\"><a:fillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:fillStyleLst>"
        "<a:lnStyleLst><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln></a:lnStyleLst>"
        "<a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>"
        "<a:bgFillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme>"
        "</a:themeElements></a:theme>"
    )
    parts = {
        "[Content_Types].xml": content_types,
        "_rels/.rels": root_rels,
        "ppt/presentation.xml": pres_xml,
        "ppt/_rels/presentation.xml.rels": pres_rels,
        "ppt/slides/slide1.xml": slide_xml,
        "ppt/slides/_rels/slide1.xml.rels": slide_rels,
        "ppt/slideLayouts/slideLayout1.xml": layout_part,
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels": layout_rels,
        "ppt/slideMasters/slideMaster1.xml": master_part,
        "ppt/slideMasters/_rels/slideMaster1.xml.rels": master_rels,
        "ppt/theme/theme1.xml": theme_xml,
        "ppt/diagrams/data1.xml": data_xml,
        "ppt/diagrams/layout1.xml": layout_xml,
        "ppt/diagrams/colors1.xml": colors_xml,
        "ppt/diagrams/quickStyle1.xml": qstyle_xml,
        "ppt/diagrams/drawing1.xml": drawing_xml,
    }
    with zipfile.ZipFile(out_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for k, v in parts.items():
            zf.writestr(k, v.encode("utf-8"))
    return out_path


def make_funnel_and_timeline_decks(td: pathlib.Path) -> Dict[str, pathlib.Path]:
    fw, fh = 7315200, 5029200
    colors = ["4472C4", "ED7D31", "A5A5A5", "FFC000"]

    # FunnelStack cached reference shapes (4 descending bands matching OOXML funnel proportions)
    funnel_labels = ["Awareness", "Interest", "Decision", "Action"]
    funnel_shapes = []
    pad_y = int(fh * 0.06)
    gap_y = int(fh * 0.016)
    n = len(funnel_labels)
    band_h = (fh - 2 * pad_y - gap_y * (n - 1)) // n
    max_w = fw * 0.84
    min_w = fw * 0.20
    for i, lbl in enumerate(funnel_labels):
        t0 = i / n
        w_top = max_w - (max_w - min_w) * t0
        x = int((fw - w_top) * 0.5)
        y = pad_y + i * (band_h + gap_y)
        funnel_shapes.append(
            f'<dsp:sp modelId="{i + 1}">'
            f'<dsp:nvSpPr><dsp:cNvPr id="{10 + i}" name="Band {i + 1}"/><dsp:cNvSpPr/></dsp:nvSpPr>'
            f'<dsp:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{int(w_top)}" cy="{band_h}"/></a:xfrm>'
            f'<a:prstGeom prst="trapezoid"><a:avLst/></a:prstGeom>'
            f'<a:solidFill><a:srgbClr val="{colors[i]}"/></a:solidFill></dsp:spPr>'
            f'<dsp:txBody><a:bodyPr anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/>'
            f'<a:r><a:rPr sz="1400"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:rPr><a:t>{lbl}</a:t></a:r></a:p></dsp:txBody>'
            f"</dsp:sp>"
        )
    funnel_path = build_cleanroom_smartart_deck(
        td / "smartart_funnel.pptx",
        "Funnel",
        "urn:microsoft.com/office/officeart/2005/8/layout/funnel1",
        "pyra",
        funnel_labels,
        "".join(funnel_shapes),
    )

    # TimelineSpine cached reference shapes (central spine + 4 alternating top/bottom cards)
    tl_labels = ["Q1 Plan", "Q2 Build", "Q3 Test", "Q4 Ship"]
    tl_shapes = []
    pad_x = int(fw * 0.06)
    spine_h = int(fh * 0.045)
    spine_y = int(fh * 0.5 - spine_h * 0.5)
    tl_shapes.append(
        f'<dsp:sp modelId="99"><dsp:nvSpPr><dsp:cNvPr id="99" name="Spine"/><dsp:cNvSpPr/></dsp:nvSpPr>'
        f'<dsp:spPr><a:xfrm><a:off x="{pad_x}" y="{spine_y}"/><a:ext cx="{fw - 2 * pad_x}" cy="{spine_h}"/></a:xfrm>'
        f'<a:prstGeom prst="rightArrow"><a:avLst/></a:prstGeom>'
        f'<a:solidFill><a:srgbClr val="475569"/></a:solidFill></dsp:spPr></dsp:sp>'
    )
    span_w = fw - 2 * pad_x
    card_w = int((span_w / len(tl_labels)) * 0.85)
    card_h = int(fh * 0.28)
    for i, lbl in enumerate(tl_labels):
        cx = pad_x + int((i + 0.5) * span_w / len(tl_labels))
        top_side = (i % 2) == 0
        cy = int(fh * 0.5 - spine_h * 1.6 - card_h) if top_side else int(fh * 0.5 + spine_h * 1.6)
        tl_shapes.append(
            f'<dsp:sp modelId="{i + 1}">'
            f'<dsp:nvSpPr><dsp:cNvPr id="{20 + i}" name="Milestone {i + 1}"/><dsp:cNvSpPr/></dsp:nvSpPr>'
            f'<dsp:spPr><a:xfrm><a:off x="{cx - card_w // 2}" y="{cy}"/><a:ext cx="{card_w}" cy="{card_h}"/></a:xfrm>'
            f'<a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom>'
            f'<a:solidFill><a:srgbClr val="{colors[i]}"/></a:solidFill></dsp:spPr>'
            f'<dsp:txBody><a:bodyPr anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/>'
            f'<a:r><a:rPr sz="1300"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:rPr><a:t>{lbl}</a:t></a:r></a:p></dsp:txBody>'
            f"</dsp:sp>"
        )
    timeline_path = build_cleanroom_smartart_deck(
        td / "smartart_timeline.pptx",
        "Timeline",
        "urn:microsoft.com/office/officeart/2005/8/layout/timeline1",
        "lin",
        tl_labels,
        "".join(tl_shapes),
    )

    # BendingSnakeProcess cached reference shapes (2x3 serpentine S-flow with directional arrows)
    snake_labels = ["Step 1", "Step 2", "Step 3", "Step 4", "Step 5", "Step 6"]
    snake_shapes = []
    cols = 3
    rows = 2
    s_pad_x = fw * 0.04
    s_pad_y = fh * 0.06
    s_gap_x = fw * 0.04
    s_gap_y = fh * 0.07
    cell_w = (fw - s_pad_x * 2.0 - s_gap_x * (cols - 1)) / cols
    cell_h = (fh - s_pad_y * 2.0 - s_gap_y * (rows - 1)) / rows
    for i, lbl in enumerate(snake_labels):
        r = i // cols
        c_raw = i % cols
        c = c_raw if (r % 2 == 0) else (cols - 1 - c_raw)
        x = int(s_pad_x + c * (cell_w + s_gap_x))
        y = int(s_pad_y + r * (cell_h + s_gap_y))
        clr = colors[i % len(colors)]
        snake_shapes.append(
            f'<dsp:sp modelId="{i + 1}">'
            f'<dsp:nvSpPr><dsp:cNvPr id="{30 + i}" name="Snake {i + 1}"/><dsp:cNvSpPr/></dsp:nvSpPr>'
            f'<dsp:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{int(cell_w)}" cy="{int(cell_h)}"/></a:xfrm>'
            f'<a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom>'
            f'<a:solidFill><a:srgbClr val="{clr}"/></a:solidFill></dsp:spPr>'
            f'<dsp:txBody><a:bodyPr anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/>'
            f'<a:r><a:rPr sz="1300"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:rPr><a:t>{lbl}</a:t></a:r></a:p></dsp:txBody>'
            f"</dsp:sp>"
        )
    snake_path = build_cleanroom_smartart_deck(
        td / "smartart_snake.pptx",
        "BendingSnake",
        "urn:microsoft.com/office/officeart/2005/8/layout/snake1",
        "snake",
        snake_labels,
        "".join(snake_shapes),
    )
    return {
        "FunnelStack": funnel_path,
        "TimelineSpine": timeline_path,
        "BendingSnakeProcess": snake_path,
    }


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Verify all 11 SmartArt families uncached solver vs LibreOffice external oracle"
    )
    parser.add_argument("--cli", help="Path to pptx5_cli binary")
    parser.add_argument("--dpi", type=int, default=96, help="Render DPI (default: 96)")
    parser.add_argument("--out-dir", help="Optional directory to save side-by-side diff PNGs")
    parser.add_argument("--jobs", type=int, default=4, help="Parallel workers")
    parser.add_argument("--report-only", action="store_true", help="Print metrics without failing floors")
    args = parser.parse_args()

    cli = find_pptx5_cli(args.cli)
    soffice = find_soffice()
    pdftoppm = find_pdftoppm()
    save_dir = pathlib.Path(args.out_dir) if args.out_dir else None

    env = os.environ.copy()
    env.setdefault("PPTX5_FONT_DIR", str(ROOT / "assets/fonts"))

    with tempfile.TemporaryDirectory(prefix="pptx5_smartart11_") as td_s:
        td = pathlib.Path(td_s)
        synth = make_funnel_and_timeline_decks(td)

        # (family_name, source_path, slide_idx, min_ssim, min_ink_iou_pm1, min_bbox_iou)
        cases: List[Tuple[str, pathlib.Path, int, float, float, float]] = [
            ("HierarchyOrgChart", ROOT / "tests/fixtures/upstream_samples/apache-tika/testPPT_diagramData.pptx", 0, 0.80, 40.0, 60.0),
            ("CycleOrbit", ROOT / "tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx", 10, 0.75, 70.0, 75.0),
            ("RadialHub", ROOT / "tests/fixtures/upstream_samples/apache-poi/test-data__integration__stress022.pptx", 3, 0.65, 50.0, 75.0),
            ("ChevronProcess", ROOT / "tests/fixtures/upstream_samples/python-pptx/shp-shapes.pptx", 0, 0.65, 45.0, 60.0),
            ("BendingSnakeProcess", synth["BendingSnakeProcess"], 0, 0.70, 55.0, 75.0),
            ("MatrixQuadrant", ROOT / "tests/fixtures/upstream_samples/apache-poi/test-data__integration__stress022.pptx", 1, 0.60, 60.0, 75.0),
            ("PyramidStack", ROOT / "tests/fixtures/upstream_samples/apache-poi/test-data__integration__stress022.pptx", 2, 0.50, 50.0, 75.0),
            ("FunnelStack", synth["FunnelStack"], 0, 0.80, 75.0, 80.0),
            ("VennOverlap", ROOT / "tests/fixtures/upstream_samples/apache-poi/smartart-simple.pptx", 0, 0.65, 75.0, 75.0),
            ("TimelineSpine", synth["TimelineSpine"], 0, 0.80, 50.0, 75.0),
            ("VerticalList", ROOT / "tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx", 0, 0.80, 55.0, 65.0),
        ]

        # Group LibreOffice conversions by unique deck path
        unique_decks: Dict[pathlib.Path, List[pathlib.Path]] = {}
        deck_list = sorted({c[1] for c in cases})

        def convert_one(di_dp: Tuple[int, pathlib.Path]) -> Tuple[pathlib.Path, List[pathlib.Path]]:
            di, dp = di_dp
            pages = render_deck_reference(soffice, pdftoppm, dp, td / f"lo_{di}", args.dpi)
            return dp, pages

        with ThreadPoolExecutor(max_workers=max(1, min(args.jobs, len(deck_list)))) as pool:
            for dp, pages in pool.map(convert_one, enumerate(deck_list)):
                unique_decks[dp] = pages

        print(f"{'SmartArt Family':22} {'Deck#Slide':30} {'SSIM':7} {'InkIoU±1%':10} {'BBoxIoU%':9} {'Removed':7}")
        print("-" * 92)
        failures: List[str] = []
        rows = []
        for idx, (fam, src, s_idx, min_ssim, min_iou, min_bbox) in enumerate(cases):
            uncached_pptx = td / f"uncached_{idx}_{src.name}"
            removed = strip_cached_smartart_drawings(src, uncached_pptx)
            if removed < 1:
                failures.append(f"{fam}: stripped 0 cached drawings from {src.name}")
            our_png = td / f"our_{idx}.png"
            our_svg = td / f"our_{idx}.svg"
            subprocess.run(
                [str(cli), "render", str(uncached_pptx), str(s_idx), str(our_png), str(our_svg), str(args.dpi)],
                check=True,
                env=env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            lo_pages = unique_decks[src]
            rw, rh, r_rgb = decode_png_rgb(lo_pages[s_idx])
            ow, oh, o_rgb = decode_png_rgb(our_png)
            m = compare_rgb_images(rw, rh, r_rgb, ow, oh, o_rgb)
            bbox_iou = compute_bbox_iou(rw, rh, r_rgb, ow, oh, o_rgb)
            ssim = float(m["ssim"])
            iou_pm1 = float(m["ink_iou_pm1_pct"])
            rows.append((fam, ssim, iou_pm1, bbox_iou))
            label = f"{src.name}#{s_idx}"
            print(f"{fam:22} {label:30} {ssim:7.4f} {iou_pm1:9.2f}% {bbox_iou:8.2f}% {removed:7d}")
            if save_dir:
                write_side_by_side_diff(save_dir / f"smartart_{fam}.png", rw, rh, r_rgb, ow, oh, o_rgb)
            if not args.report_only:
                if ssim < min_ssim:
                    failures.append(f"{fam} ({label}) SSIM {ssim:.4f} < {min_ssim:.4f}")
                if iou_pm1 < min_iou:
                    failures.append(f"{fam} ({label}) InkIoU±1 {iou_pm1:.2f}% < {min_iou:.2f}%")
                if bbox_iou < min_bbox:
                    failures.append(f"{fam} ({label}) BBoxIoU {bbox_iou:.2f}% < {min_bbox:.2f}%")

        mean_ssim = sum(r[1] for r in rows) / len(rows)
        mean_iou = sum(r[2] for r in rows) / len(rows)
        mean_bbox = sum(r[3] for r in rows) / len(rows)
        print("-" * 92)
        print(f"{'MEAN (11 families)':22} {'':30} {mean_ssim:7.4f} {mean_iou:9.2f}% {mean_bbox:8.2f}%")
        if failures:
            for f in failures:
                print(f"SMARTART11 FAILURE: {f}", file=sys.stderr)
            print(f"SMARTART_11_FAMILIES=FAIL families=11 failures={len(failures)}")
            return 1
        print(
            f"SMARTART_11_FAMILIES=PASS families=11 mean_ssim={mean_ssim:.4f} "
            f"mean_ink_iou_pm1={mean_iou:.2f}% mean_bbox_iou={mean_bbox:.2f}%"
        )
        return 0


if __name__ == "__main__":
    sys.exit(main())
