#!/usr/bin/env python3
"""Golden gate for Track T.

Checks:
 1. every corpus case has a golden and every golden has a case;
 2. golden `oracle` matches corpus/oracle.json (name + version);
 3. golden `case` is a repo-relative path under corpus/cases;
 4. goldens are committed and unchanged versus git HEAD (use --allow-diff to
    accept regenerated goldens after intentional oracle updates).
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SUITES = ["core", "builtins", "linalg", "program", "sparse", "lang", "toolbox", "io", "table"]

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--allow-diff", action="store_true",
                    help="do not fail when goldens differ from git HEAD")
    args = ap.parse_args()
    lock = json.loads((ROOT / "corpus" / "oracle.json").read_text())
    errors = []
    total = 0
    for suite in SUITES:
        cases = {p.stem: p for p in (ROOT / "corpus" / "cases" / suite).glob("*.m")}
        goldens = {p.stem: p for p in (ROOT / "corpus" / "golden" / suite).glob("*.json")}
        for stem in sorted(set(cases) - set(goldens)):
            errors.append(f"{suite}/{stem}: missing golden")
        for stem in sorted(set(goldens) - set(cases)):
            errors.append(f"{suite}/{stem}: golden without case")
        for stem in sorted(set(cases) & set(goldens)):
            total += 1
            doc = json.loads(goldens[stem].read_text())
            oracle = doc.get("oracle", {})
            if suite == "table":
                # GNU Octave has no table class: table goldens are self-goldens
                # recorded with `adytum oracle record --suite table`.
                if oracle.get("name") != "adytum":
                    errors.append(f"{suite}/{stem}: expected adytum self-golden, got {oracle}")
            elif oracle.get("name") != lock["name"] or oracle.get("version") != lock["version"]:
                errors.append(
                    f"{suite}/{stem}: oracle {oracle} != locked "
                    f"{lock['name']} {lock['version']}"
                )
            case = doc.get("case", "")
            if case.startswith("/") or not case.startswith("corpus/cases/"):
                errors.append(f"{suite}/{stem}: non-portable case path '{case}'")
    if not args.allow_diff:
        proc = subprocess.run(
            ["git", "status", "--porcelain", "--", "corpus/golden"],
            cwd=ROOT, capture_output=True, text=True,
        )
        changed = [l for l in proc.stdout.splitlines() if l.strip()]
        if changed:
            errors.append("goldens differ from git HEAD: " + ", ".join(changed[:8]))
    for e in errors:
        print("FAIL", e)
    print(f"golden gate: {total} goldens, {len(errors)} problems")
    return 1 if errors else 0

if __name__ == "__main__":
    raise SystemExit(main())
