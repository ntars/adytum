#!/usr/bin/env python3
"""RT-10a: API gap ledger over corpus/api_285.txt + coverage-matrix consistency.

Default: probes exist() for the 285-name checklist in a single adytum process
and writes docs/api-gap.md (name | exist | P/N | owner card | note) together
with the P-class gap count.

--check: verifies the consistency invariants used by verify_claims.sh:
  * coverage-matrix.md has no xlabel3/sgtitle3 typo rows;
  * every '有' row is implemented (source-derived set == exist>0) and has at
    least one usage case under corpus/cases (word-boundary grep);
  * every '无' row is listed in docs/compat.md or marked 待补（RT-10b/c） in
    docs/api-gap.md;
  * docs/api-gap.md's gap count matches a fresh measurement of the checklist.
"""
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHECKLIST = ROOT / "corpus" / "api_285.txt"
MATRIX = ROOT / "docs" / "coverage-matrix.md"
COMPAT = ROOT / "docs" / "compat.md"
LEDGER = ROOT / "docs" / "api-gap.md"

# N-class (non-target) names: interactive GUI / specialized toolboxes / web / xml.
N_CLASS = {
    # Interactive GUI / professional toolboxes / web / XML / symbolic /
    # parallel / Simulink: declared non-target in compat.md (RT-10d).
    "uifigure", "appdesigner", "guide", "uibutton", "uidropdown", "uitable",
    "ss", "tf", "step", "bode", "lsim", "ssdata",
    "pdepe", "bvp4c", "ode45", "ode15s",
    "ga", "particleswarm", "simulannealbnd", "fseminf",
    "dlarray", "tall", "datastore", "mapreduce", "parfeval",
    "batch", "distributed", "gcp",
    "delay", "transfer", "sim", "compile", "get_param", "set_param",
    "open_system", "matlabFunction", "sym", "syms", "vpa", "latex",
    "webread", "webwrite", "websave", "urlread", "urlwrite",
    "xmlread", "xmlwrite", "videoinput", "wiener2",
    "audioinfo", "audioplayer", "audiorecorder", "audiodevinfo", "daqlist",
    "daqread", "serial", "tcpclient", "udpport", "webcam", "serialport",
    "bluetooth", "usb", "visa", "instrument",
}


def grade(name):
    return "N" if name in N_CLASS else "P"


def owner(name, exist, missing):
    if exist > 0:
        return "已实现"
    g = grade(name)
    if g == "N":
        return "N"
    if missing:
        return "RT-10b/c"
    return "RT-10b/c"


def implemented_from_source():
    lib = (ROOT / "crates" / "adytum-builtins" / "src" / "lib.rs").read_text()
    m = re.search(
        r"pub fn builtin_names\(\) -> &'static \[&'static str\] \{\s*&\[(.*?)\]",
        lib, re.S,
    )
    builtins = set(re.findall(r'"([A-Za-z0-9_]+)"', m.group(1))) if m else set()
    vm = (ROOT / "crates" / "adytum-vm" / "src" / "lib.rs").read_text()
    i = vm.index("VM_BUILTIN_NAMES")
    j = vm.index("&[", i)
    k = vm.index("];", j)
    vm_names = set(re.findall(r'"([A-Za-z0-9_]+)"', vm[j:k]))
    stdlib = {f.stem for f in (ROOT / "stdlib").glob("*.m")}
    return {n for n in (builtins | vm_names | stdlib) if n and n[0].isalpha()}


def find_bin():
    env = os.environ.get("ADYTUM_BIN")
    if env and Path(env).is_file():
        return env
    for cand in ("target/debug/adytum", "target/release/adytum"):
        p = ROOT / cand
        if p.is_file():
            return str(p)
    return None


def probe_exist(names):
    """Batch-probe exist(name) in one adytum process; None if no binary."""
    binary = find_bin()
    if binary is None:
        return None
    with tempfile.TemporaryDirectory() as td:
        out = Path(td) / "exists.txt"
        mfile = Path(td) / "probe.m"
        lines = ["names = {"]
        for n in names:
            lines.append(f"  '{n}'")
        lines.append("};")
        lines.append("fid = fopen('" + str(out) + "', 'w');")
        lines.append("for k = 1:numel(names)")
        lines.append("  fprintf(fid, '%s %d\\n', names{k}, exist(names{k}));")
        lines.append("end")
        lines.append("fclose(fid);")
        mfile.write_text("\n".join(lines) + "\n")
        proc = subprocess.run([binary, "run", str(mfile)], capture_output=True, text=True)
        if proc.returncode != 0 or not out.exists():
            print("api_gap: adytum probe failed:", proc.stderr[:400], file=sys.stderr)
            return None
        res = {}
        for line in out.read_text().splitlines():
            p = line.split()
            if len(p) >= 2:
                res[p[0]] = int(p[1])
    return res


def load_matrix():
    rows = []
    for line in MATRIX.read_text().splitlines():
        m = re.match(r"\| `([^`]+)` \| (有|无) \|", line)
        if m:
            rows.append((m.group(1), m.group(2)))
    return rows


def load_checklist():
    return sorted({ln.strip() for ln in CHECKLIST.read_text().splitlines() if ln.strip()})


def read_corpus_text():
    return "\n".join(p.read_text(errors="ignore") for p in (ROOT / "corpus" / "cases").rglob("*.m"))


def main():
    check = "--check" in sys.argv[1:]
    names = load_checklist()
    matrix = load_matrix()
    impl = implemented_from_source()
    corpus = read_corpus_text()
    errors = []

    if any(n in ("xlabel3", "sgtitle3") for n, _ in matrix):
        errors.append("coverage-matrix still contains xlabel3/sgtitle3 penmanship errors")

    exist_map = probe_exist(sorted(set(names) | {n for n, _ in matrix}))
    if exist_map is None:
        # Fall back to the source-derived set (equivalent to exist>0).
        exist_map = {n: (5 if n in impl else 0) for n in set(names) | {n for n, _ in matrix}}

    # Matrix invariants.
    missed = []
    for n, status in matrix:
        ex = exist_map.get(n, 0)
        if status == "有":
            if ex == 0:
                errors.append(f"coverage-matrix '{n}' marked 有 but exist() == 0")
            if not re.search(r"(?<![A-Za-z0-9_])" + re.escape(n) + r"(?![A-Za-z0-9_])", corpus):
                missed.append(n)
        else:
            if ex > 0:
                errors.append(f"coverage-matrix '{n}' marked 无 but exist() == {ex}")
    for n in missed:
        errors.append(f"coverage-matrix '{n}' marked 有 but no usage case in corpus/cases")
    compat_text = COMPAT.read_text() if COMPAT.exists() else ""
    ledger_text = LEDGER.read_text() if LEDGER.exists() else ""
    for n, status in matrix:
        if status != "无":
            continue
        in_compat = re.search(r"(?<![A-Za-z0-9_])" + re.escape(n) + r"(?![A-Za-z0-9_])", compat_text)
        in_ledger = None
        for line in ledger_text.splitlines():
            if f"`{n}`" in line and "待补（RT-10b/c）" in line:
                in_ledger = line
                break
        if not in_compat and in_ledger is None:
            errors.append(f"coverage-matrix '{n}' marked 无 but not in compat.md or 待补 in api-gap.md")

    # Gap count of the 285-name checklist.
    gaps_p = 0
    for n in names:
        ex = exist_map.get(n, 0)
        if grade(n) == "P" and ex == 0:
            gaps_p += 1
    if not check:
        lines = [
            "# API gap ledger (RT-10a)",
            "",
            "Generated by `scripts/api_gap.py` from `corpus/api_285.txt`,",
            "`docs/coverage-matrix.md` and `docs/compat.md`.",
            "",
            "| Name | exist() | Grade | Owner | Note |",
            "|---|---|---|---|---|",
        ]
        for n in names:
            ex = exist_map.get(n, 0)
            g = grade(n)
            o = owner(n, ex, matrix and any(mn == n and ms == "无" for mn, ms in matrix))
            if ex > 0:
                note = "implemented"
            elif g == "N":
                note = "non-target (N class)"
            else:
                note = "待补（RT-10b/c）"
            lines.append(f"| `{n}` | {ex} | {g} | {o} | {note} |")
        # Append missing matrix functions that are not in the checklist.
        listed = set(names)
        extra_missing = [n for n, st in matrix if st == "无" and n not in listed]
        if extra_missing:
            lines += ["", "Matrix `无` rows not in the checklist:", ""]
            for n in extra_missing:
                g = grade(n)
                note = "待补（RT-10b/c）" if g == "P" else "N（非目标）"
                lines.append(f"| `{n}` | 0 | {g} | {'RT-10b/c' if g == 'P' else 'N'} | {note} |")
        lines += [
            "",
            f"P-class gaps (unimplemented): **{gaps_p}**",
            f"Total checklist names: {len(names)}",
            f"Names with exist()>0: {sum(1 for n in names if exist_map.get(n, 0) > 0)}",
            "",
        ]
        LEDGER.write_text("\n".join(lines) + "\n")
    else:
        m = re.search(r"P-class gaps \(unimplemented\): \*\*(\d+)\*\*", ledger_text)
        if not m:
            errors.append("docs/api-gap.md lacks the P-class gap count line")
        elif int(m.group(1)) != gaps_p:
            errors.append(
                f"docs/api-gap.md gap count {m.group(1)} != measured {gaps_p}"
            )

    if errors:
        for e in errors[:40]:
            print("api_gap FAIL:", e, file=sys.stderr)
        if len(errors) > 40:
            print(f"api_gap FAIL: ... and {len(errors) - 40} more", file=sys.stderr)
        sys.exit(1)
    if not check:
        print(f"api_gap: wrote docs/api-gap.md ({len(names)} names, {gaps_p} P-class gaps)")
    return 0


if __name__ == "__main__":
    main()
