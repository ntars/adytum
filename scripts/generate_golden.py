#!/usr/bin/env python3
"""Generates Track T golden JSON files by running each corpus case on the
local GNU Octave (external oracle). Golden files are checked in; Octave is
never linked into the product."""
from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", default="core")
    parser.add_argument("--only", default=None, help="case stem filter")
    args = parser.parse_args()

    cases_dir = ROOT / "corpus" / "cases" / args.suite
    golden_dir = ROOT / "corpus" / "golden" / args.suite
    golden_dir.mkdir(parents=True, exist_ok=True)
    files = sorted(cases_dir.glob("*.m"))
    if args.only:
        files = [f for f in files if args.only in f.stem]
    failures = 0
    for case in files:
        out = golden_dir / f"{case.stem}.json"
        rel_case = case.relative_to(ROOT).as_posix()
        code = (
            "addpath('%s'); oracle_case('%s', '%s');"
            % (ROOT / "scripts", rel_case, out)
        )
        proc = subprocess.run(
            ["octave", "--no-gui", "--quiet", "--eval", code],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0 or not out.exists():
            failures += 1
            print(f"FAIL {case.name}: {proc.stderr.strip()[:200]}")
            continue
        doc = json.loads(out.read_text())
        if doc.get("error"):
            print(f"ERR  {case.name}: {doc['error']['identifier']}")
        else:
            print(f"OK   {case.name}: class={doc['class']} size={doc['size']}")
    print(f"{len(files) - failures}/{len(files)} golden files written")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
