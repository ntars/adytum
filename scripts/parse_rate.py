#!/usr/bin/env python3
"""Parse-rate measurement for `.m` sources.

Usage:
    scripts/parse_rate.py <path> [<path> ...] [--binary PATH] [--json]

Each <path> is a `.m` file or a directory searched recursively. The script
runs `adytum parse --json` for every file and reports how many parsed
cleanly (`ast_ok == true`). External corpora (for example an Octave source
tree) are only passed on the command line and are never copied into the
repository.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

_OCTAVE_DIALECT = re.compile(
    r"(^\s*#)"                                  # # line comment
    r"|(\bendif\b|\bendfunction\b|\bendfor\b|\bendwhile\b|\bendswitch\b"
    r"|\bend_try_catch\b|\bend_unwind_protect\b)"
    r"|(!=|\+=|-=|\*=|/=|\*\*)"
)


def uses_octave_dialect(source: str) -> bool:
    """True when the file relies on Octave-only syntax (not valid MATLAB)."""
    for line in source.splitlines():
        if _OCTAVE_DIALECT.search(line):
            return True
    return False


def collect(paths: list[str]) -> list[pathlib.Path]:
    files: list[pathlib.Path] = []
    for raw in paths:
        path = pathlib.Path(raw)
        if path.is_dir():
            files.extend(sorted(path.rglob("*.m")))
        else:
            files.append(path)
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="+", help=".m files or directories")
    parser.add_argument("--binary", default="target/release/adytum")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--skip-octave-dialect", action="store_true",
                        help="skip files using Octave-only syntax (# comments, endif, !=, ...)")
    args = parser.parse_args()

    files = collect(args.paths)
    skipped_dialect = 0
    if args.skip_octave_dialect:
        kept = []
        for f in files:
            try:
                if uses_octave_dialect(f.read_text(errors="replace")):
                    skipped_dialect += 1
                    continue
            except OSError:
                pass
            kept.append(f)
        files = kept
    if not files:
        print("parse_rate: no .m files found", file=sys.stderr)
        return 2

    ok = 0
    failures: list[dict] = []
    for path in files:
        proc = subprocess.run(
            [args.binary, "parse", str(path), "--json"],
            capture_output=True,
            text=True,
        )
        report = None
        try:
            report = json.loads(proc.stdout.strip().splitlines()[-1])
        except (json.JSONDecodeError, IndexError):
            pass
        if proc.returncode == 0 and report and report.get("ast_ok") is True:
            ok += 1
        else:
            failures.append(
                {
                    "file": str(path),
                    "returncode": proc.returncode,
                    "diagnostics": (report or {}).get("diagnostics", []),
                    "stderr": proc.stderr.strip(),
                }
            )

    total = len(files)
    rate = ok / total if total else 0.0
    summary = {
        "files_total": total,
        "files_parsed": ok,
        "parse_rate": rate,
        "dialect_skipped": skipped_dialect,
        "failures": failures[:1000],
    }
    if args.json:
        print(json.dumps(summary))
    else:
        print(f"parsed {ok}/{total} ({rate:.2%})")
        for failure in failures[:20]:
            print(f"  FAIL {failure['file']}: {failure['diagnostics'] or failure['stderr']}")
    # Gate threshold used by the M1 checklist.
    return 0 if rate >= 0.99 else 1


if __name__ == "__main__":
    raise SystemExit(main())
