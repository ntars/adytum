#!/usr/bin/env python3
"""Golden gate for Track T (self-developed corpus).

Checks:
 1. every corpus case has a golden and every golden has a case;
 2. golden `oracle` matches corpus/oracle.json (self-developed identity);
 3. golden `case` is a repo-relative path under corpus/cases;
 4. goldens carry a `source {kind, note}` (schema v2); schema v1 is treated
    as legacy and only tolerated in non-core suites;
 5. every `corpus/analytic_required.txt` entry is present and `analytic`;
 6. per-suite analytic ratio meets `corpus/analytic_policy.json` (ratchet:
    the policy only goes up);
 7. goldens are committed and unchanged versus git HEAD (use --allow-diff to
    accept regenerated goldens after intentional updates).
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SUITES = [
    "core", "builtins", "linalg", "program", "sparse", "lang",
    "toolbox", "toolbox2", "io", "table", "gpu",
]
CORE_SUITES = {"core", "builtins", "linalg", "program", "sparse", "lang"}
VALID_KINDS = {"analytic", "self-recorded"}
MIN_NOTE_CHARS = 8


def golden_source(doc: dict, suite: str, label: str, errors: list):
    """Returns 'analytic', 'self-recorded' or None (invalid)."""
    schema = doc.get("schema")
    if schema == "adytum.oracle.golden/v1":
        if suite in CORE_SUITES:
            errors.append(f"{label}: legacy v1 golden not allowed in core suite")
            return None
        return "self-recorded"
    if schema != "adytum.oracle.golden/v2":
        errors.append(f"{label}: unknown schema {schema!r}")
        return None
    src = doc.get("source")
    if not isinstance(src, dict):
        errors.append(f"{label}: missing source{{kind,note}}")
        return None
    kind = src.get("kind")
    if kind not in VALID_KINDS:
        errors.append(f"{label}: bad source.kind {kind!r}")
        return None
    note = src.get("note") or ""
    if kind == "self-recorded" and len(note.strip()) < MIN_NOTE_CHARS:
        errors.append(
            f"{label}: self-recorded needs a note >= {MIN_NOTE_CHARS} chars explaining why"
        )
        return None
    return kind


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--allow-diff", action="store_true",
                    help="do not fail when goldens differ from git HEAD")
    ap.add_argument("--root", default=str(ROOT),
                    help="repository root (default: this checkout)")
    args = ap.parse_args()
    root = Path(args.root).resolve()
    lock = json.loads((root / "corpus" / "oracle.json").read_text())
    errors = []
    total = 0
    required_path = root / "corpus" / "analytic_required.txt"
    required = []
    if required_path.exists():
        for line in required_path.read_text().splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                required.append(line)
    policy_path = root / "corpus" / "analytic_policy.json"
    policy = json.loads(policy_path.read_text()) if policy_path.exists() else {}
    required_set = set(required)
    seen_required = set()
    for suite in SUITES:
        cases = {p.stem: p for p in (root / "corpus" / "cases" / suite).glob("*.m")}
        goldens = {p.stem: p for p in (root / "corpus" / "golden" / suite).glob("*.json")}
        for stem in sorted(set(cases) - set(goldens)):
            errors.append(f"{suite}/{stem}: missing golden")
        for stem in sorted(set(goldens) - set(cases)):
            errors.append(f"{suite}/{stem}: golden without case")
        n_analytic = 0
        n_self = 0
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
            key = f"{suite}/{stem}"
            kind = golden_source(doc, suite, key, errors)
            if kind == "analytic":
                n_analytic += 1
            elif kind == "self-recorded":
                n_self += 1
            if key in required_set:
                seen_required.add(key)
                if kind != "analytic":
                    errors.append(f"{key}: listed in analytic_required but source.kind is {kind}")
        for key in required:
            if key.startswith(suite + "/") and key not in seen_required:
                errors.append(f"{key}: analytic_required entry has no matching case/golden")
        counted = n_analytic + n_self
        ratio = (n_analytic / counted) if counted else 0.0
        min_ratio = float(policy.get(suite, 0.0))
        print(
            f"analytic ratio: {suite:9s} {n_analytic}/{counted} = {ratio:.4f} "
            f"(policy min {min_ratio:.4f})"
        )
        if ratio < min_ratio - 1e-12:
            errors.append(
                f"{suite}: analytic ratio {ratio:.4f} below policy {min_ratio:.4f} "
                f"(analytic {n_analytic}, self-recorded {n_self})"
            )
    # Formats suite: self-authored binary samples under corpus/formats/<fmt>/
    # with JSON goldens under corpus/golden/formats/<fmt>/.
    fmt_root = root / "corpus" / "formats"
    fmt_golden_root = root / "corpus" / "golden" / "formats"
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
    plot_root = root / "corpus" / "plot"
    plot_golden_root = root / "corpus" / "golden" / "plot"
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
    if not args.allow_diff and root == ROOT:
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
