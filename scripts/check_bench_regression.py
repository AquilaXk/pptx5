#!/usr/bin/env python3
"""Benchmark Baseline & Regression Gate for pptx5.

Compares `pptx5_cli bench --json <iters>` output against `benches/baseline.json`
and fails non-zero if any stage regresses past its ceiling or invariant fails.

Usage:
  python3 scripts/check_bench_regression.py --measured ci_bench_out/bench.json
  python3 scripts/check_bench_regression.py --cli ./target/release/pptx5_cli --iters 10
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_BASELINE = ROOT / "benches/baseline.json"


def main() -> int:
    parser = argparse.ArgumentParser(description="Check pptx5 benchmark regression against baseline")
    parser.add_argument("--baseline", default=str(DEFAULT_BASELINE), help="Path to baseline.json")
    parser.add_argument("--measured", help="Path to existing bench.json output")
    parser.add_argument("--cli", help="Path to pptx5_cli binary to execute directly")
    parser.add_argument("--iters", type=int, default=10, help="Benchmark iterations when using --cli")
    args = parser.parse_args()

    baseline = json.loads(pathlib.Path(args.baseline).read_text(encoding="utf-8"))

    if args.measured:
        data = json.loads(pathlib.Path(args.measured).read_text(encoding="utf-8"))
    elif args.cli:
        env = os.environ.copy()
        env.setdefault("PPTX5_FONT_DIR", str(ROOT / "assets/fonts"))
        proc = subprocess.run(
            [args.cli, "bench", "--json", str(args.iters)],
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
            check=True,
        )
        data = json.loads(proc.stdout)
    else:
        print("ERROR: provide either --measured <file> or --cli <binary>", file=sys.stderr)
        return 2

    max_ratio_global = float(baseline.get("max_regression_ratio", 2.0))
    if max_ratio_global > 2.0 + 1e-9:
        print(
            f"BENCH_REGRESSION_FAIL: baseline max_regression_ratio={max_ratio_global} exceeds policy cap 2.0x",
            file=sys.stderr,
        )
        return 1

    failures: list[str] = []
    print(f"{'Metric':18} {'Baseline':>12} {'Measured':>12} {'Ceiling':>12} {'Ratio':>8} {'Status':>8}")
    print("-" * 76)
    for key, spec in baseline["metrics"].items():
        if key not in data:
            failures.append(f"missing measured metric '{key}'")
            continue
        base_v = float(spec["baseline"])
        meas_v = float(data[key])
        metric_ratio = float(spec.get("max_ratio", max_ratio_global))
        if metric_ratio > 2.0 + 1e-9:
            failures.append(f"{key}: configured max_ratio {metric_ratio:.2f}x > 2.00x policy cap")
            continue
        ceil_v = base_v * metric_ratio
        if "max_allowed" in spec:
            ceil_v = min(ceil_v, float(spec["max_allowed"]))
        unit = spec["unit"]
        ratio = meas_v / base_v if base_v > 0 else 0.0
        ok = meas_v <= ceil_v
        if not ok:
            failures.append(f"{key}: {meas_v:.3f}{unit} > ceiling {ceil_v:.3f}{unit} ({ratio:.2f}x baseline, cap {metric_ratio:.2f}x)")
        print(
            f"{key:18} {base_v:10.3f}{unit:>2} {meas_v:10.3f}{unit:>2} "
            f"{ceil_v:10.3f}{unit:>2} {ratio:7.2f}x {'PASS' if ok else 'FAIL':>8}"
        )

    inv = baseline.get("invariants", {})
    if int(data.get("slides", 0)) < int(inv.get("min_slides", 1)):
        failures.append(f"slides {data.get('slides')} < {inv.get('min_slides')}")
    if float(data.get("query_speedup", 0.0)) < float(inv.get("min_query_speedup", 1.0)):
        failures.append(
            f"query_speedup {data.get('query_speedup')} < {inv.get('min_query_speedup')}"
        )

    if failures:
        for f in failures:
            print(f"BENCH_REGRESSION_FAIL: {f}", file=sys.stderr)
        return 1

    print(
        f"BENCH_REGRESSION_GATE=PASS metrics={len(baseline['metrics'])} "
        f"query_speedup={float(data['query_speedup']):.2f}x"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
