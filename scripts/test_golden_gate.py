#!/usr/bin/env python3
"""Self-tests for scripts/golden_gate.py (RT-11a)."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "scripts" / "golden_gate.py"


def make_root(tmp: Path):
    (tmp / "corpus" / "cases" / "core").mkdir(parents=True)
    (tmp / "corpus" / "golden" / "core").mkdir(parents=True)
    (tmp / "corpus" / "oracle.json").write_text(
        json.dumps({"name": "adytum", "version": "1.0.0"})
    )
    (tmp / "corpus" / "cases" / "core" / "a.m").write_text("result = 1;\n")
    write_golden(tmp, "core", "a", "analytic", "exact 1")


def write_golden(tmp: Path, suite: str, stem: str, kind, note, schema="adytum.oracle.golden/v2",
                 include_source=True):
    doc = {
        "schema": schema,
        "case": f"corpus/cases/{suite}/{stem}.m",
        "oracle": {"name": "adytum", "version": "1.0.0"},
        "error": None, "class": "double", "size": [1, 1],
        "value": {"kind": "numeric", "re": [1.0], "im": [0.0]},
    }
    if include_source:
        doc["source"] = {"kind": kind, "note": note}
    (tmp / "corpus" / "golden" / suite / f"{stem}.json").write_text(json.dumps(doc))


def run_gate(root: Path):
    p = subprocess.run([sys.executable, str(GATE), "--root", str(root)],
                       capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


def main() -> int:
    failures = []
    with tempfile.TemporaryDirectory() as d:
        tmp = Path(d)
        make_root(tmp)
        rc, out = run_gate(tmp)
        if rc != 0:
            failures.append(f"valid fixture should pass: {out}")
        # 1) v2 golden missing source -> FAIL
        write_golden(tmp, "core", "a", None, "", include_source=False)
        rc, out = run_gate(tmp)
        if rc == 0 or "missing source" not in out:
            failures.append(f"missing source not caught: rc={rc} {out}")
        write_golden(tmp, "core", "a", "analytic", "exact 1")
        # 2) required case marked self-recorded -> FAIL
        (tmp / "corpus" / "analytic_required.txt").write_text("core/a\n")
        write_golden(tmp, "core", "a", "self-recorded", "legacy sample value 1")
        rc, out = run_gate(tmp)
        if rc == 0 or "analytic_required" not in out:
            failures.append(f"required self-recorded not caught: rc={rc} {out}")
        write_golden(tmp, "core", "a", "analytic", "exact 1")
        # 3) policy ratio above actual -> FAIL with both numbers
        (tmp / "corpus" / "cases" / "core" / "b.m").write_text("result = 2;\n")
        write_golden(tmp, "core", "b", "self-recorded", "hand-computed example value 2")
        (tmp / "corpus" / "analytic_policy.json").write_text(json.dumps({"core": 0.6}))
        rc, out = run_gate(tmp)
        if rc == 0 or "below policy" not in out:
            failures.append(f"policy breach not caught: rc={rc} {out}")
        (tmp / "corpus" / "analytic_policy.json").write_text(json.dumps({"core": 0.5}))
        rc, out = run_gate(tmp)
        if rc != 0:
            failures.append(f"ratio 0.5 should meet policy 0.5: {out}")
        (tmp / "corpus" / "cases" / "core" / "b.m").unlink()
        (tmp / "corpus" / "golden" / "core" / "b.json").unlink()
        # 4) legacy v1 in a core suite -> FAIL
        write_golden(tmp, "core", "a", None, None, schema="adytum.oracle.golden/v1",
                     include_source=False)
        rc, out = run_gate(tmp)
        if rc == 0 or "legacy v1" not in out:
            failures.append(f"v1 core not caught: rc={rc} {out}")
        # 5) self-recorded with short note -> FAIL
        write_golden(tmp, "core", "a", "self-recorded", "short")
        rc, out = run_gate(tmp)
        if rc == 0 or "note" not in out:
            failures.append(f"short note not caught: rc={rc} {out}")
    if failures:
        for f in failures:
            print("FAIL", f)
        return 1
    print("golden gate self-tests: all passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
