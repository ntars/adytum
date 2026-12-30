#!/usr/bin/env python3
"""Bench regression gate: compares `adytum bench --suite perf --json` with a
checked-in baseline and fails when any case is more than THRESHOLD slower.

Baseline format (bench/baseline.json):
    {"schema": "adytum.bench.baseline/v1",
     "machine_note": "...", "cases": {"perf.case": 123.4, ...}}

Times vary by machine, so the default threshold is deliberately loose (25%)
and cases may be skipped with --skip. Regenerate the baseline on a quiet
machine with --update.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

THRESHOLD = 0.25

# Absolute ceilings (ms) for the core performance categories. A relative
# threshold alone can be defeated by an inflated baseline, so a case above
# its absolute ceiling always fails.
ABSOLUTE_LIMITS = {
    "perf.scalar_loop_1e7": 12000.0,
    "perf.matmul_1000x1000": 5000.0,
    "perf.fft_1024": 5000.0,
    "perf.csv_read_10mb": 5000.0,
    "perf.str_concat_1e5": 500.0,
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/release/adytum")
    parser.add_argument("--baseline", default="bench/baseline.json")
    parser.add_argument("--update", action="store_true", help="write the baseline instead of checking")
    parser.add_argument("--threshold", type=float, default=THRESHOLD)
    parser.add_argument("--noise-floor", type=float, default=5.0, help="skip cases faster than this (ms)")
    parser.add_argument("--suite", default="perf", help="bench suite name (perf, big)")
    parser.add_argument("--runs", type=int, default=0, help="repeat runs (0 = auto: 3 for perf, 1 otherwise)")
    args = parser.parse_args()
    runs_n = args.runs if args.runs > 0 else (3 if args.suite == "perf" else 1)

    # Micro-benchmarks are noisy: run three times and take the per-case median.
    runs: list[dict[str, float]] = []
    paths: dict[str, str | None] = {}
    for _ in range(runs_n):
        proc = subprocess.run(
            [args.binary, "bench", "--suite", args.suite, "--json"],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            print(proc.stderr, file=sys.stderr)
            return 1
        report = json.loads(proc.stdout)
        for c in report["cases"]:
            paths.setdefault(c["name"], c.get("path"))
        runs.append({c["name"]: c["duration_ms"] for c in report["cases"]})
    current: dict[str, float] = {}
    for name in runs[0]:
        values = sorted(r[name] for r in runs if name in r)
        current[name] = values[len(values) // 2]
    if args.suite == "perf":
        run_names = [n for n, p in paths.items() if p == "run"]
        if not run_names:
            print("FAIL missing run-path case in bench output (expected path=run)")
            return 1
        if not all(p in ("eval_capture", "run") for p in paths.values() if p is not None):
            print(f"FAIL unknown path values in bench output: {paths}")
            return 1

    baseline_path = pathlib.Path(args.baseline)
    if args.update or not baseline_path.exists():
        baseline_path.parent.mkdir(parents=True, exist_ok=True)
        baseline_path.write_text(
            json.dumps(
                {
                    "schema": "adytum.bench.baseline/v1",
                    "machine_note": "regenerate on a quiet machine with scripts/bench_gate.py --update",
                    "cases": current,
                },
                indent=2,
            )
            + "\n"
        )
        print(f"baseline written to {baseline_path}")
        return 0

    baseline = json.loads(baseline_path.read_text())
    if args.suite == "perf":
        for n, p in paths.items():
            if p == "run" and n not in baseline.get("cases", {}):
                print(f"FAIL baseline lacks run-path case {n}")
                return 1
    failures = 0
    for name, base_ms in baseline.get("cases", {}).items():
        if base_ms < args.noise_floor:
            print(f"skip       {name}: baseline {base_ms:.3f} ms below noise floor")
            continue
        if name not in current:
            print(f"MISSING {name} (baseline has it, current run does not)")
            failures += 1
            continue
        cur = current[name]
        cap = ABSOLUTE_LIMITS.get(name)
        if cap is not None and cur > cap:
            print(f"ABSOLUTE  {name}: {cur:.3f} ms exceeds cap {cap:.1f} ms")
            failures += 1
            continue
        limit = base_ms * (1.0 + args.threshold)
        status = "ok" if cur <= limit else "REGRESSION"
        print(f"{status:10} {name}: {cur:.3f} ms (baseline {base_ms:.3f}, limit {limit:.3f})")
        if cur > limit:
            failures += 1
    if failures:
        print(f"bench gate failed: {failures} case(s) regressed > {args.threshold:.0%}")
        return 1
    print("bench gate passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
