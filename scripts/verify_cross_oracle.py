#!/usr/bin/env python3
"""Cross-oracle verification: python-pptx -> Rust pptx5 engine -> lossless round-trip -> python-pptx."""

import hashlib
import pathlib
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile
from pptx import Presentation
from pptx.enum.shapes import MSO_SHAPE
from pptx.util import Emu

ROOT = pathlib.Path(__file__).resolve().parents[1]


def raw_entry_hashes(pptx_path: pathlib.Path) -> dict:
    hashes = {}
    with zipfile.ZipFile(pptx_path, "r") as zf:
        for info in zf.infolist():
            if not info.is_dir():
                data = zf.read(info.filename)
                hashes[info.filename] = hashlib.sha256(data).hexdigest()
    return hashes


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = pathlib.Path(tmp)
        src_pptx = tmp_dir / "oracle_in.pptx"
        out_pptx = tmp_dir / "oracle_out.pptx"
        out_svg = tmp_dir / "slide0.svg"

        prs = Presentation()
        s0 = prs.slides.add_slide(prs.slide_layouts[0])
        s0.shapes.title.text = "Original Inherited Title"
        rr = s0.shapes.add_shape(
            MSO_SHAPE.ROUNDED_RECTANGLE,
            Emu(914400),
            Emu(2743200),
            Emu(2743200),
            Emu(1371600),
        )
        rr.text = "Rounded Box"

        s1 = prs.slides.add_slide(prs.slide_layouts[1])
        s1.shapes.title.text = "Untouched Slide Two"
        s1.notes_slide.notes_text_frame.text = "Untouched speaker notes payload"
        prs.save(str(src_pptx))

        before_hashes = raw_entry_hashes(src_pptx)

        proc = subprocess.run(
            [
                "cargo",
                "run",
                "--quiet",
                "--bin",
                "pptx5_cli",
                "--",
                str(src_pptx),
                str(out_pptx),
                str(out_svg),
            ],
            cwd=str(ROOT),
            check=True,
            capture_output=True,
            text=True,
        )
        print(proc.stdout.strip())

        svg_tree = ET.fromstring(out_svg.read_text(encoding="utf-8"))
        assert svg_tree.tag.endswith("svg")
        svg_raw = out_svg.read_text(encoding="utf-8")
        assert "pptx5 Rust Clean-Room Verified" in svg_raw
        assert " A " in svg_raw, "expected roundedRect arc command in SVG path"

        after_hashes = raw_entry_hashes(out_pptx)
        untouched_checked = 0
        for name, digest in before_hashes.items():
            if name == "ppt/slides/slide1.xml":
                assert after_hashes[name] != digest, "edited slide1.xml must change"
            else:
                assert after_hashes[name] == digest, f"untouched part mutated: {name}"
                untouched_checked += 1

        reloaded = Presentation(str(out_pptx))
        assert len(reloaded.slides) == 2
        edited_shape = reloaded.slides[0].shapes[0]
        assert edited_shape.left == 1828800
        assert edited_shape.top == 914400
        assert edited_shape.text == "pptx5 Rust Clean-Room Verified"
        assert str(edited_shape.fill.fore_color.rgb) == "1E88E5"
        assert reloaded.slides[1].shapes.title.text == "Untouched Slide Two"
        assert (
            reloaded.slides[1].notes_slide.notes_text_frame.text
            == "Untouched speaker notes payload"
        )

        print(
            f"CROSS_ORACLE=PASS untouched_parts_byte_identical={untouched_checked} "
            f"svg_bytes={out_svg.stat().st_size} roundtrip_pptx_bytes={out_pptx.stat().st_size}"
        )


if __name__ == "__main__":
    main()
