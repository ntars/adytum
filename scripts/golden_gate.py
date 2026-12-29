#!/usr/bin/env python3
"""Golden gate for Track T (self-developed corpus).

Checks:
 1. every corpus case has a golden and every golden has a case;
 2. golden `oracle` matches corpus/oracle.json (self-developed identity);
 3. golden `case` is a repo-relative path under corpus/cases;
 4. goldens are committed and unchanged versus git HEAD (use --allow-diff to
    accept regenerated goldens after intentional updates).
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SUITES = ["core", "builtins", "linalg", "program", "sparse", "lang", "toolbox", "toolbox2", "io", "table", "gpu"]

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
            if oracle.get("name") != lock["name"] or oracle.get("version") != lock["version"]:
                errors.append(
                    f"{suite}/{stem}: golden self-identity {oracle} != locked "
                    f"{lock['name']} {lock['version']}"
                )
            case = doc.get("case", "")
            if case.startswith("/") or not case.startswith("corpus/cases/"):
                errors.append(f"{suite}/{stem}: non-portable case path '{case}'")
    # Formats suite: self-authored binary samples under corpus/formats/<fmt>/
    # with JSON goldens under corpus/golden/formats/<fmt>/.
    fmt_root = ROOT / "corpus" / "formats"
    fmt_golden_root = ROOT / "corpus" / "golden" / "formats"
    if fmt_root.is_dir():
        for sample in sorted(fmt_root.glob("*/*")):
            if not sample.is_file():
                continue
            gpath = fmt_golden_root / sample.parent.name / (sample.stem + ".json")
            if not gpath.exists():
                errors.append(f"formats/{sample.parent.name}/{sample.name}: missing golden")
                continue
            try:
                doc = json.loads(gpath.read_text())
            except Exception as exc:  # noqa: BLE001
                errors.append(f"formats/{sample.parent.name}/{sample.name}: bad golden JSON: {exc}")
                continue
            if doc.get("schema") != "adytum.formats/v1":
                errors.append(f"formats/{sample.parent.name}/{sample.name}: bad schema")
            if "inspect" not in doc:
                errors.append(f"formats/{sample.parent.name}/{sample.name}: golden lacks inspect")
            oracle = doc.get("oracle", {})
            if oracle.get("name") != lock["name"] or oracle.get("version") != lock["version"]:
                errors.append(f"formats/{sample.parent.name}/{sample.name}: oracle mismatch")
            total += 1
    # Plot suite: corpus/plot/<name>.m with sha256 goldens under
    # corpus/golden/plot/<name>.json.
    plot_root = ROOT / "corpus" / "plot"
    plot_golden_root = ROOT / "corpus" / "golden" / "plot"
    if plot_root.is_dir():
        for case in sorted(plot_root.glob("*.m")):
            gpath = plot_golden_root / (case.stem + ".json")
            if not gpath.exists():
                errors.append(f"plot/{case.stem}: missing golden")
                continue
            try:
                doc = json.loads(gpath.read_text())
            except Exception as exc:  # noqa: BLE001
                errors.append(f"plot/{case.stem}: bad golden JSON: {exc}")
                continue
            if doc.get("schema") != "adytum.plot/v1":
                errors.append(f"plot/{case.stem}: bad schema")
            if not doc.get("sha256"):
                errors.append(f"plot/{case.stem}: golden lacks sha256")
            total += 1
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
