#!/usr/bin/env python3
"""Counts #[test] per crate and checks docs/testing.md's snapshot table."""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def counts():
    out = {}
    for d in sorted((ROOT / "crates").iterdir()):
        if not d.is_dir():
            continue
        n = 0
        for f in d.rglob("*.rs"):
            n += len(re.findall(r"#\[test\]", f.read_text(errors="ignore")))
        out[d.name] = n
    return out


def main() -> int:
    c = counts()
    doc = (ROOT / "docs" / "testing.md").read_text()
    section = doc.split("Test count snapshot", 1)[-1].split("\n## ", 1)[0]
    errors = []
    for name, n in c.items():
        m = re.search(rf"\| `{re.escape(name)}` \| (\d+) \|", section)
        if not m:
            errors.append(f"missing row {name}")
        elif int(m.group(1)) != n:
            errors.append(f"{name}: doc {m.group(1)} != actual {n}")
    if "--write" in sys.argv:
        rows = "\n".join(f"| `{k}` | {v} |" for k, v in c.items())
        print(rows)
        return 0
    if errors:
        for e in errors:
            print("FAIL", e)
        return 1
    print(f"test counts: {len(c)} crates, {sum(c.values())} tests, doc in sync")
    return 0


if __name__ == "__main__":
    sys.exit(main())
