#!/usr/bin/env python3
"""Scans .m files for constructs worth reviewing when migrating (MB-06)."""
import argparse
import pathlib
import re
import sys

PATTERNS = [
    (r'\bkeyboard\b', 'keyboard (not supported)'),
    (r'\bdbstop\b|\bdbstep\b|\bdbcont\b', 'interactive debugger (not supported)'),
    (r'\bglobal\b', 'global variable'),
    (r'\beval\(', 'eval (dynamic code)'),
    (r'\b(loadlibrary|calllib)\b', 'FFI call'),
    (r'#', 'hash comment dialect (not MATLAB-compatible)'),
]

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("path", nargs="?", default=".")
    args = ap.parse_args()
    root = pathlib.Path(args.path)
    files = [root] if root.is_file() else sorted(root.rglob("*.m"))
    total = 0
    for f in files:
        text = f.read_text(errors="ignore")
        hits = []
        for pat, desc in PATTERNS:
            if re.search(pat, text):
                hits.append(desc)
        if hits:
            print(f"{f}: {', '.join(hits)}")
            total += 1
    print(f"migrate_m: scanned {len(files)} files, {total} with notes")
    return 0

if __name__ == "__main__":
    sys.exit(main())
