#!/usr/bin/env python3
"""Scans .m files for function usage and reports coverage against the
implemented function set (MB-01, observation only — not a gate).
"""
import argparse
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def implemented():
    lib = (ROOT / "crates" / "adytum-builtins" / "src" / "lib.rs").read_text()
    m = re.search(r"pub fn builtin_names\(\) -> &'static \[&'static str\] \{\s*&\[(.*?)\]", lib, re.S)
    builtins = set(re.findall(r'"([A-Za-z0-9_]+)"', m.group(1))) if m else set()
    vm = (ROOT / "crates" / "adytum-vm" / "src" / "lib.rs").read_text()
    i = vm.index("VM_BUILTIN_NAMES")
    j = vm.index("&[", i)
    k = vm.index("];", j)
    vm_names = set(re.findall(r'"([A-Za-z0-9_]+)"', vm[j:k]))
    stdlib = {f.stem for f in (ROOT / "stdlib").glob("*.m")}
    return builtins | vm_names | stdlib


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("path", nargs="?", default="examples")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    root = pathlib.Path(args.path)
    files = [root] if root.is_file() else sorted(root.rglob("*.m"))
    impl = implemented()
    used = set()
    for f in files:
        text = f.read_text(errors="ignore")
        for m in re.finditer(r"\b([A-Za-z][A-Za-z0-9_]*)\s*\(", text):
            used.add(m.group(1))
    known = used & impl
    unknown = sorted(used - impl)
    rate = len(known) / len(used) if used else 1.0
    report = {
        "files": len(files),
        "called": len(used),
        "implemented": len(known),
        "unknown": unknown[:50],
        "coverage": round(rate, 4),
    }
    if args.json:
        print(json.dumps(report))
    else:
        print(f"compat_scan: {len(files)} files, {len(known)}/{len(used)} called names implemented ({rate*100:.1f}%)")
        if unknown:
            print("unknown:", ", ".join(unknown[:20]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
