#!/usr/bin/env python3
"""Deterministic Corpus Feature Tagger & Feature x Sample Coverage Matrix Gate.

Scans every `.pptx` in `tests/fixtures/upstream_samples/` and
`tests/fixtures/targeted_samples/`, classifies OOXML feature presence, writes:
  - `tests/fixtures/corpus_feature_tags.tsv`
  - `docs/CORPUS_FEATURE_MATRIX.md`

Usage:
  python3 scripts/corpus_feature_matrix.py --update
  python3 scripts/corpus_feature_matrix.py --check
"""

from __future__ import annotations

import argparse
import pathlib
import sys
import zipfile
from typing import Dict, List, Set, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[1]
UPSTREAM_DIR = ROOT / "tests/fixtures/upstream_samples"
TARGETED_DIR = ROOT / "tests/fixtures/targeted_samples"
TSV_PATH = ROOT / "tests/fixtures/corpus_feature_tags.tsv"
MD_PATH = ROOT / "docs/CORPUS_FEATURE_MATRIX.md"

FEATURES: List[Tuple[str, str, int]] = [
    ("shapes", "DrawingML auto-shapes / text boxes (`p:sp`)", 50),
    ("groups", "Nested group shapes (`p:grpSp`)", 20),
    ("tables", "DrawingML tables (`a:tbl`)", 20),
    ("charts", "Native ChartML charts (`ppt/charts/chart*.xml`)", 15),
    ("chartex", "ChartEx modern charts (`cx:chart` / `chartEx*.xml`)", 3),
    ("smartart", "SmartArt diagrams (`ppt/diagrams/data*.xml`)", 5),
    ("uncached_smartart", "SmartArt without cached `drawing*.xml` (live solver)", 3),
    ("animations", "SMIL timing trees (`p:timing`)", 10),
    ("transitions", "Slide transitions (`p:transition`)", 5),
    ("media", "Embedded raster/vector media (`ppt/media/`)", 30),
    ("math", "Office MathML (`m:oMath` / `a14:m`)", 3),
    ("ink", "Digital ink strokes (`ppt/ink/` / `inkML`)", 4),
    ("embedded_fonts", "Embedded font parts (`ppt/fonts/` / `embeddedFontLst`)", 4),
    ("comments", "Slide comments (`ppt/comments/`)", 3),
    ("masters", "Slide masters (`ppt/slideMasters/`)", 100),
    ("wordart", "WordArt text warps (`a:prstTxWarp`)", 3),
    ("hyperlinks", "Action hyperlinks (`a:hlinkClick`)", 15),
    ("notes", "Speaker notes slides (`ppt/notesSlides/`)", 15),
]


def scan_pptx_features(path: pathlib.Path) -> Tuple[int, Set[str], bool]:
    """Return (slide_count, feature_set, valid_zip)."""
    feats: Set[str] = set()
    try:
        with zipfile.ZipFile(path, "r") as zf:
            names = zf.namelist()
            slide_count = sum(
                1 for n in names if n.startswith("ppt/slides/slide") and n.endswith(".xml")
            )
            has_dgm_data = any(
                n.startswith("ppt/diagrams/data") and n.endswith(".xml") for n in names
            )
            has_dgm_drawing = any(
                n.startswith("ppt/diagrams/drawing") and n.endswith(".xml") for n in names
            )
            if has_dgm_data:
                feats.add("smartart")
                if not has_dgm_drawing:
                    feats.add("uncached_smartart")
            if any(n.startswith("ppt/charts/chartEx") and n.endswith(".xml") for n in names):
                feats.add("chartex")
            if any(
                n.startswith("ppt/charts/chart")
                and not n.startswith("ppt/charts/chartEx")
                and n.endswith(".xml")
                for n in names
            ):
                feats.add("charts")
            if any(n.startswith("ppt/media/") and not n.endswith("/") for n in names):
                feats.add("media")
            if any(n.startswith("ppt/ink/") and not n.endswith("/") for n in names):
                feats.add("ink")
            if any(n.startswith("ppt/fonts/") and not n.endswith("/") for n in names):
                feats.add("embedded_fonts")
            if any(n.startswith("ppt/comments/") and n.endswith(".xml") for n in names):
                feats.add("comments")
            if any(n.startswith("ppt/slideMasters/") and n.endswith(".xml") for n in names):
                feats.add("masters")
            if any(n.startswith("ppt/notesSlides/") and n.endswith(".xml") for n in names):
                feats.add("notes")

            for name in names:
                if not (name.endswith(".xml") or name.endswith(".rels")):
                    continue
                if name.startswith("ppt/media/"):
                    continue
                try:
                    raw = zf.read(name)
                except Exception:
                    continue
                if b"<p:sp" in raw:
                    feats.add("shapes")
                if b"<p:grpSp" in raw:
                    feats.add("groups")
                if b"<a:tbl" in raw:
                    feats.add("tables")
                if b"<cx:chart" in raw or b"drawing/2014/chartex" in raw.lower():
                    feats.add("chartex")
                if b"<p:timing" in raw:
                    feats.add("animations")
                if b"<p:transition" in raw:
                    feats.add("transitions")
                if b"oMath" in raw or b"<a14:m" in raw:
                    feats.add("math")
                if b"InkML" in raw or b"inkml" in raw or b"<p14:ink" in raw or b"<a14:ink" in raw:
                    feats.add("ink")
                if b"embeddedFontLst" in raw:
                    feats.add("embedded_fonts")
                if b"prstTxWarp" in raw:
                    feats.add("wordart")
                if b"hlinkClick" in raw:
                    feats.add("hyperlinks")
            return slide_count, feats, True
    except Exception:
        return 0, feats, False


def collect_rows() -> List[Dict[str, object]]:
    rows: List[Dict[str, object]] = []
    for tier, base in (("upstream", UPSTREAM_DIR), ("targeted", TARGETED_DIR)):
        if not base.is_dir():
            continue
        for p in sorted(base.rglob("*.pptx")):
            rel = p.relative_to(ROOT).as_posix()
            slides, feats, valid = scan_pptx_features(p)
            rows.append(
                {
                    "tier": tier,
                    "rel_path": rel,
                    "slides": slides,
                    "valid_zip": valid,
                    "features": sorted(feats),
                }
            )
    return rows


def render_tsv(rows: List[Dict[str, object]]) -> str:
    lines = ["tier\trel_path\tslides\tvalid_zip\tfeatures"]
    for r in rows:
        feats = ",".join(r["features"]) if r["features"] else "-"
        lines.append(
            f"{r['tier']}\t{r['rel_path']}\t{r['slides']}\t{1 if r['valid_zip'] else 0}\t{feats}"
        )
    return "\n".join(lines) + "\n"


def render_markdown(rows: List[Dict[str, object]]) -> str:
    upstream_rows = [r for r in rows if r["tier"] == "upstream"]
    targeted_rows = [r for r in rows if r["tier"] == "targeted"]
    total_slides = sum(int(r["slides"]) for r in rows)

    lines = [
        "# pptx5 Corpus Feature Coverage Matrix",
        "",
        "Generated deterministically by `python3 scripts/corpus_feature_matrix.py --update` and verified in CI via `--check`.",
        "",
        f"- **Total fixtures**: `{len(rows)}` `.pptx` decks (`{len(upstream_rows)}` upstream corpus + `{len(targeted_rows)}` targeted clean-room fixtures, `{total_slides}` total slides).",
        "- **Per-file tags**: `tests/fixtures/corpus_feature_tags.tsv`.",
        "",
        "## Feature x Sample Coverage Matrix",
        "",
        "| Feature Tag | OOXML Scope | Upstream Decks | Targeted Decks | Total Decks | Minimum Gate | Status |",
        "| :--- | :--- | ---: | ---: | ---: | ---: | :---: |",
    ]
    for tag, desc, min_count in FEATURES:
        u_cnt = sum(1 for r in upstream_rows if tag in r["features"])
        t_cnt = sum(1 for r in targeted_rows if tag in r["features"])
        tot = u_cnt + t_cnt
        status = "PASS" if tot >= min_count else "FAIL"
        lines.append(
            f"| `{tag}` | {desc} | `{u_cnt}` | `{t_cnt}` | **`{tot}`** | `>= {min_count}` | {status} |"
        )

    lines.extend(
        [
            "",
            "## Targeted Sparse-Feature Fixtures (`tests/fixtures/targeted_samples/`)",
            "",
            "Added to eliminate historical corpus skew in `ink`, `embedded_fonts`, `math`, `chartex`, and `uncached_smartart` while keeping `tests/fixtures/upstream_samples/` strictly immutable.",
            "",
            "| Fixture | Slides | Detected Feature Tags |",
            "| :--- | ---: | :--- |",
        ]
    )
    for r in targeted_rows:
        fname = pathlib.Path(str(r["rel_path"])).name
        ftags = ", ".join(f"`{f}`" for f in r["features"])
        lines.append(f"| `{fname}` | `{r['slides']}` | {ftags} |")
    lines.append("")
    return "\n".join(lines)


def check_thresholds(rows: List[Dict[str, object]]) -> List[str]:
    failures: List[str] = []
    for tag, _desc, min_count in FEATURES:
        tot = sum(1 for r in rows if tag in r["features"])
        if tot < min_count:
            failures.append(f"feature '{tag}' has {tot} decks < required minimum {min_count}")
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description="Corpus feature tagger & coverage matrix")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--update", action="store_true", help="Regenerate TSV and Markdown matrix")
    mode.add_argument("--check", action="store_true", help="Verify TSV, Markdown, and coverage floors")
    args = parser.parse_args()

    rows = collect_rows()
    tsv_out = render_tsv(rows)
    md_out = render_markdown(rows)
    failures = check_thresholds(rows)

    if args.update:
        TSV_PATH.parent.mkdir(parents=True, exist_ok=True)
        TSV_PATH.write_text(tsv_out, encoding="utf-8")
        MD_PATH.write_text(md_out, encoding="utf-8")
        print(
            f"CORPUS_FEATURE_MATRIX_UPDATED decks={len(rows)} "
            f"features={len(FEATURES)} failures={len(failures)}"
        )
        if failures:
            for f in failures:
                print(f"THRESHOLD_FAIL: {f}", file=sys.stderr)
            return 1
        return 0

    # --check mode
    if not TSV_PATH.is_file() or TSV_PATH.read_text(encoding="utf-8") != tsv_out:
        print(f"STALE_OR_MISSING: {TSV_PATH.relative_to(ROOT)} (run --update)", file=sys.stderr)
        return 1
    if not MD_PATH.is_file() or MD_PATH.read_text(encoding="utf-8") != md_out:
        print(f"STALE_OR_MISSING: {MD_PATH.relative_to(ROOT)} (run --update)", file=sys.stderr)
        return 1
    if failures:
        for f in failures:
            print(f"THRESHOLD_FAIL: {f}", file=sys.stderr)
        return 1
    print(f"CORPUS_FEATURE_MATRIX=PASS decks={len(rows)} features={len(FEATURES)} failures=0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
