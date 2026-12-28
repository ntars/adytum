#!/usr/bin/env python3
"""Generates/checks the plot suite golden hashes.

Each `corpus/plot/<name>.m` case draws a figure and writes
`/tmp/adytum_plot_<name>.svg`. This script runs every case with the built
`adytum` binary, computes the SVG sha256 and writes
`corpus/golden/plot/<name>.json` (schema `adytum.plot/v1`).

Usage:
    python3 scripts/gen_plot_golden.py [--bin target/release/adytum] [--check]
"""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default="")
    ap.add_argument("--check", action="store_true", help="compare without rewriting")
    args = ap.parse_args()

    binary = args.bin
    if not binary:
        for cand in ["target/release/adytum", "target/debug/adytum"]:
            if (ROOT / cand).exists():
                binary = str(ROOT / cand)
                break
    if not binary:
        print("no adytum binary found", file=sys.stderr)
        return 2

    cases = sorted((ROOT / "corpus" / "plot").glob("*.m"))
    golden_dir = ROOT / "corpus" / "golden" / "plot"
    golden_dir.mkdir(parents=True, exist_ok=True)
    changed = 0
    for case in cases:
        name = case.stem
        out = pathlib.Path(f"/tmp/adytum_plot_{name}.svg")
        if out.exists():
            out.unlink()
        proc = subprocess.run([binary, "run", str(case)], capture_output=True, text=True)
        if proc.returncode != 0 or not out.exists():
            print(f"FAIL {name}: rc={proc.returncode} {proc.stderr.strip()[:200]}", file=sys.stderr)
            return 1
        data = out.read_bytes()
        doc = {
            "schema": "adytum.plot/v1",
            "case": f"corpus/plot/{case.name}",
            "sha256": hashlib.sha256(data).hexdigest(),
            "bytes": len(data),
        }
        gpath = golden_dir / f"{name}.json"
        if args.check:
            if not gpath.exists():
                print(f"FAIL {name}: missing golden", file=sys.stderr)
                return 1
            old = json.loads(gpath.read_text())
            if old.get("sha256") != doc["sha256"]:
                print(f"FAIL {name}: sha256 mismatch", file=sys.stderr)
                return 1
        else:
            gpath.write_text(json.dumps(doc, indent=2) + "\n")
            changed += 1
    if args.check:
        print(f"plot golden check: {len(cases)} cases ok")
    else:
        print(f"plot goldens written: {changed}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
