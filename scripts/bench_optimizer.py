#!/usr/bin/env python3
"""5x interleaved release-mode benchmark vetting pptx5-query optimizer
(Group AABB Predicate Pushdown + Projection Pushdown + CSE Geometry/Glyph Cache +
Phase 4 O(log R + log C) Sub-Table Cell Viewport Pushdown +
Phase 5 O(log N) Monotonic Chart Series Viewport Culling & Projection::CHARTS Pushdown)
following pstack benchmark-checklist."""

import math
import pathlib
import re
import statistics
import subprocess
import tempfile
from pptx import Presentation
from pptx.chart.data import XyChartData
from pptx.dml.color import RGBColor
from pptx.enum.chart import XL_CHART_TYPE
from pptx.enum.shapes import MSO_SHAPE
from pptx.util import Inches, Pt

ROOT = pathlib.Path(__file__).resolve().parents[1]


def build_heavy_deck(path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    slide = prs.slides.add_slide(prs.slide_layouts[6])

    presets = [
        MSO_SHAPE.STAR_5_POINT,
        MSO_SHAPE.ROUNDED_RECTANGLE,
        MSO_SHAPE.RIGHT_ARROW,
        MSO_SHAPE.HEXAGON,
        MSO_SHAPE.DONUT,
        MSO_SHAPE.CHEVRON,
    ]

    for gx in range(4):
        for gy in range(3):
            grp = slide.shapes.add_group_shape()
            base_x = 0.2 + gx * 2.45
            base_y = 0.2 + gy * 2.40
            for k in range(20):
                lx = base_x + (k % 5) * 0.42
                ly = base_y + (k // 5) * 0.52
                sh = grp.shapes.add_shape(
                    presets[k % len(presets)],
                    Inches(lx),
                    Inches(ly),
                    Inches(0.36),
                    Inches(0.42),
                )
                sh.fill.solid()
                sh.fill.fore_color.rgb = RGBColor(30, 136, 229)
                sh.line.fill.background()
                p = sh.text_frame.paragraphs[0]
                r = p.add_run()
                r.text = f"Node {gx}-{gy}-{k}"

    prs.save(str(path))


def build_heavy_table_deck(path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(14.0)
    slide = prs.slides.add_slide(prs.slide_layouts[6])
    tbl_sh = slide.shapes.add_table(40, 12, Inches(0.1), Inches(0.1), Inches(9.6), Inches(13.2))
    tbl = tbl_sh.table
    for r in range(40):
        for c in range(12):
            p = tbl.cell(r, c).text_frame.paragraphs[0]
            run = p.add_run()
            run.text = f"R{r}C{c}"
            run.font.size = Pt(10)
    prs.save(str(path))


def build_heavy_chart_deck(path: pathlib.Path) -> None:
    prs = Presentation()
    prs.slide_width = Inches(10.0)
    prs.slide_height = Inches(7.5)
    slide = prs.slides.add_slide(prs.slide_layouts[6])
    xy_data = XyChartData()
    for s_idx in range(3):
        ser = xy_data.add_series(f"Sensor-{s_idx}")
        for i in range(800):
            x = float(i) * 0.125
            y = 50.0 + 20.0 * math.sin(x * 0.2 + s_idx) + 0.05 * x
            ser.add_data_point(x, y)
    slide.shapes.add_chart(
        XL_CHART_TYPE.XY_SCATTER,
        Inches(0.5),
        Inches(0.8),
        Inches(9.0),
        Inches(5.8),
        xy_data,
    )
    prs.save(str(path))


def main() -> None:
    subprocess.run(
        ["cargo", "build", "--release", "--quiet", "--bin", "pptx5_cli"],
        cwd=str(ROOT),
        check=True,
    )
    cli_bin = ROOT / "target" / "release" / "pptx5_cli"

    with tempfile.TemporaryDirectory() as d:
        tmp = pathlib.Path(d)
        deck = tmp / "heavy_240.pptx"
        build_heavy_deck(deck)

        explain_full = subprocess.run(
            [str(cli_bin), "explain", str(deck), "0"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        explain_vp = subprocess.run(
            [str(cli_bin), "explain", str(deck), "0", "0", "0", "2286000", "1714500"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()

        print("=== EXPLAIN FULL SLIDE (240 SHAPES) ===")
        print(explain_full)
        print("=== EXPLAIN TOP-LEFT QUADRANT VIEWPORT ===")
        print(explain_vp)

        full_samples = []
        opt_samples = []
        for _ in range(5):
            out = subprocess.run(
                [str(cli_bin), "bench", str(deck), "200"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            m = re.search(
                r"full_avg_us=([0-9.]+)\s+opt_pushdown_avg_us=([0-9.]+).*full_rows=(\d+)\s+opt_rows=(\d+)",
                out,
            )
            assert m, f"unexpected bench output: {out}"
            f_us = float(m.group(1))
            o_us = float(m.group(2))
            f_rows = int(m.group(3))
            o_rows = int(m.group(4))
            assert f_rows == 240 * 200, f"expected 48000 full rows, got {f_rows}"
            assert o_rows > 0 and o_rows < f_rows
            full_samples.append(f_us)
            opt_samples.append(o_us)

        med_full = statistics.median(full_samples)
        med_opt = statistics.median(opt_samples)
        speedup = med_full / max(0.01, med_opt)
        print(
            f"BENCH_5X_INTERLEAVED_GROUP full_median_us={med_full:.2f} "
            f"(range {min(full_samples):.2f}..{max(full_samples):.2f}) "
            f"opt_median_us={med_opt:.2f} "
            f"(range {min(opt_samples):.2f}..{max(opt_samples):.2f}) "
            f"speedup={speedup:.2f}x errors=0"
        )
        assert speedup >= 1.25, f"expected measurable optimizer speedup, got {speedup:.2f}x"

        tdeck = tmp / "heavy_table_480.pptx"
        build_heavy_table_deck(tdeck)
        explain_tbl_tile = subprocess.run(
            [str(cli_bin), "explain", str(tdeck), "0", "0", "0", "1800000", "1200000"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        print("=== EXPLAIN 480-CELL TABLE TOP-LEFT VIEWPORT ===")
        print(explain_tbl_tile)

        t_full_samples = []
        t_tile_samples = []
        for _ in range(5):
            tout = subprocess.run(
                [str(cli_bin), "bench_table", str(tdeck), "80"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            tm = re.search(
                r"full_avg_us=([0-9.]+)\s+tile_avg_us=([0-9.]+).*full_cells=(\d+)\s+tile_cells=(\d+)\s+pruned_cells=(\d+)",
                tout,
            )
            assert tm, f"unexpected bench_table output: {tout}"
            tf_us = float(tm.group(1))
            tt_us = float(tm.group(2))
            full_c = int(tm.group(3))
            tile_c = int(tm.group(4))
            pruned_c = int(tm.group(5))
            assert full_c == 480 * 80
            assert tile_c < full_c and pruned_c > 400 * 80
            t_full_samples.append(tf_us)
            t_tile_samples.append(tt_us)

        t_med_full = statistics.median(t_full_samples)
        t_med_tile = statistics.median(t_tile_samples)
        t_speedup = t_med_full / max(0.01, t_med_tile)
        print(
            f"BENCH_5X_INTERLEAVED_TABLE_480 full_median_us={t_med_full:.2f} "
            f"(range {min(t_full_samples):.2f}..{max(t_full_samples):.2f}) "
            f"tile_median_us={t_med_tile:.2f} "
            f"(range {min(t_tile_samples):.2f}..{max(t_tile_samples):.2f}) "
            f"speedup={t_speedup:.2f}x errors=0"
        )
        assert t_speedup >= 3.0, f"expected >= 3x sub-table viewport pushdown speedup, got {t_speedup:.2f}x"

        cdeck = tmp / "heavy_chart_2400.pptx"
        build_heavy_chart_deck(cdeck)
        explain_chart_tile = subprocess.run(
            [str(cli_bin), "explain", str(cdeck), "0", "1150000", "900000", "380000", "4500000"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        print("=== EXPLAIN 2400-POINT SCATTER CHART SLICE VIEWPORT ===")
        print(explain_chart_tile)

        c_full_samples = []
        c_tile_samples = []
        c_proj_samples = []
        for _ in range(5):
            cout = subprocess.run(
                [str(cli_bin), "bench_chart", str(cdeck), "80"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            cm = re.search(
                r"full_avg_us=([0-9.]+)\s+tile_avg_us=([0-9.]+)\s+proj_avg_us=([0-9.]+).*full_pts=(\d+)\s+tile_pts=(\d+)\s+pruned_pts=(\d+)\s+skipped_charts=(\d+)",
                cout,
            )
            assert cm, f"unexpected bench_chart output: {cout}"
            cf_us = float(cm.group(1))
            ct_us = float(cm.group(2))
            cp_us = float(cm.group(3))
            full_p = int(cm.group(4))
            tile_p = int(cm.group(5))
            pruned_p = int(cm.group(6))
            skipped_ch = int(cm.group(7))
            assert full_p == 2400 * 80
            assert tile_p < full_p and pruned_p > 1800 * 80
            assert skipped_ch == 80
            c_full_samples.append(cf_us)
            c_tile_samples.append(ct_us)
            c_proj_samples.append(cp_us)

        c_med_full = statistics.median(c_full_samples)
        c_med_tile = statistics.median(c_tile_samples)
        c_med_proj = statistics.median(c_proj_samples)
        c_tile_speedup = c_med_full / max(0.01, c_med_tile)
        c_proj_speedup = c_med_full / max(0.01, c_med_proj)
        print(
            f"BENCH_5X_INTERLEAVED_CHART_2400 full_median_us={c_med_full:.2f} "
            f"(range {min(c_full_samples):.2f}..{max(c_full_samples):.2f}) "
            f"tile_median_us={c_med_tile:.2f} "
            f"(range {min(c_tile_samples):.2f}..{max(c_tile_samples):.2f}) "
            f"proj_median_us={c_med_proj:.2f} "
            f"tile_speedup={c_tile_speedup:.2f}x proj_speedup={c_proj_speedup:.2f}x errors=0"
        )
        assert c_tile_speedup >= 3.0, f"expected >= 3x O(log N) chart viewport culling speedup, got {c_tile_speedup:.2f}x"
        assert c_proj_speedup >= 50.0, f"expected >= 50x Projection::CHARTS pushdown speedup, got {c_proj_speedup:.2f}x"
        d_full_samples = []
        d_inc_samples = []
        for _ in range(5):
            dout = subprocess.run(
                [str(cli_bin), "bench_dirty", str(deck), "30"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            dm = re.search(
                r"full_raster_us=([0-9.]+)\s+dirty_inc_us=([0-9.]+).*dirty_tiles=(\d+)\s+dirty_px_avg=(\d+)\s+full_px=(\d+)\s+mismatches=(\d+)",
                dout,
            )
            assert dm, f"unexpected bench_dirty output: {dout}"
            df_us = float(dm.group(1))
            di_us = float(dm.group(2))
            dtiles = int(dm.group(3))
            dpx = int(dm.group(4))
            fpx = int(dm.group(5))
            mism = int(dm.group(6))
            assert mism == 0, f"expected 0 LSB pixel mismatches, got {mism}"
            assert fpx == 960 * 720
            assert 0 < dtiles < 64 and dpx < fpx
            d_full_samples.append(df_us)
            d_inc_samples.append(di_us)

        d_med_full = statistics.median(d_full_samples)
        d_med_inc = statistics.median(d_inc_samples)
        d_speedup = d_med_full / max(0.01, d_med_inc)
        print(
            f"BENCH_5X_INTERLEAVED_DIRTY_RECT_60FPS full_raster_median_us={d_med_full:.2f} "
            f"(range {min(d_full_samples):.2f}..{max(d_full_samples):.2f}) "
            f"dirty_inc_median_us={d_med_inc:.2f} "
            f"(range {min(d_inc_samples):.2f}..{max(d_inc_samples):.2f}) "
            f"speedup={d_speedup:.2f}x budget_2000us_ok={d_med_inc < 2000.0} mismatches=0"
        )
        assert d_med_inc < 2000.0, f"dirty-rect frame exceeded 2ms 60 FPS budget: {d_med_inc:.2f} us"
        assert d_speedup >= 5.0, f"expected >= 5x incremental dirty-rect speedup, got {d_speedup:.2f}x"
        print("BENCHMARK_CHECKLIST=PASS")


if __name__ == "__main__":
    main()
