#!/usr/bin/env python3
"""Regenerates self-developed Track T golden files.

All corpus cases and expected values are authored in this repository: the
binary records its own outputs via `adytum oracle record`. No external
runtime, third-party test suite or GPL material is involved.

Usage: python3 scripts/generate_golden.py [--suite core] [--only stem]
"""
import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def find_binary() -> Path:
    for cand in ("target/debug/adytum", "target/release/adytum"):
        p = ROOT / cand
        if p.exists():
            return p
    return ROOT / "target/debug/adytum"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--suite", default="all", help="suite name or 'all'")
    ap.add_argument("--only", default=None, help="case stem filter (requires --suite)")
    args = ap.parse_args()
    binary = find_binary()
    if not binary.exists():
        subprocess.run(["cargo", "build", "-q", "-p", "adytum-cli"], cwd=ROOT, check=True)
    suites = (["core", "builtins", "linalg", "program", "sparse", "lang", "toolbox", "io", "table"]
              if args.suite == "all" else [args.suite])
    rc = 0
    for suite in suites:
        proc = subprocess.run(
            [str(binary), "oracle", "record", "--suite", suite],
            cwd=ROOT, capture_output=True, text=True,
        )
        print(proc.stdout.strip() or proc.stderr.strip())
        if proc.returncode != 0:
            rc = 1
    print("Golden regeneration must be committed separately with a note.")
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
