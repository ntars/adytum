#!/usr/bin/env python3
"""Generate the docs/usability.md performance baseline table from
bench/usability_baseline.json (RT-12b/RT-08d).

Usage: python3 scripts/gen_perf_table.py          # rewrite the PERF_TABLE block
       python3 scripts/gen_perf_table.py --check  # exit 1 if out of sync
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASELINE = ROOT / "bench" / "usability_baseline.json"
USABILITY = ROOT / "docs" / "usability.md"
BEGIN = "<!-- PERF_TABLE_BEGIN -->"
END = "<!-- PERF_TABLE_END -->"
CATEGORY = {
    "perf.scalar_loop_1e7": "loop 1e7",
    "perf.matmul_1000x1000": "matmul 1000²",
    "perf.fft_1024": "FFT 1024",
    "perf.csv_read_10mb": "CSV 10 MB",
    "perf.str_concat_1e5": "string 1e5",
}


def render():
    data = json.loads(BASELINE.read_text())
    mult = data.get("threshold_multiplier", 2.0)
    cases = data["cases"]
    lines = [
        BEGIN,
        f"| Category | Case | Baseline (ms) | Limit {mult:.1f}× (ms) |",
        "|---|---|---|---|",
    ]
    for case, base in cases.items():
        cat = CATEGORY.get(case, case)
        lines.append(f"| {cat} | `{case}` | {base:.3f} | {base * mult:.1f} |")
    lines.append(END)
    return "\n".join(lines)


def main():
    check = "--check" in sys.argv[1:]
    text = USABILITY.read_text()
    if BEGIN not in text or END not in text:
        if check:
            print("gen_perf_table: docs/usability.md lacks PERF_TABLE markers", file=sys.stderr)
            return 1
        text = text.rstrip() + "\n\n" + render() + "\n"
    else:
        pre, rest = text.split(BEGIN, 1)
        _, post = rest.split(END, 1)
        wanted = render()
        current = BEGIN + rest.split(END, 1)[0] + END
        if check:
            if current.strip() != wanted.strip():
                print("gen_perf_table: PERF_TABLE block is stale", file=sys.stderr)
                return 1
            if "~7 ms" in text or "~ 7 ms" in text:
                print("gen_perf_table: stale capture-path ~7 ms claim present", file=sys.stderr)
                return 1
            return 0
        text = pre + wanted + post
    USABILITY.write_text(text)
    print("gen_perf_table: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
