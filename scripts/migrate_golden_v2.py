#!/usr/bin/env python3
"""Migrates `adytum.oracle.golden/v1` goldens to the v2 schema.

Each migrated golden gets `"schema": "adytum.oracle.golden/v2"` and a
`"source": {"kind": "self-recorded", "note": "legacy auto-recorded before RT-11a"}`
annotation unless a `source` is already present. Idempotent.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEGACY_NOTE = "legacy auto-recorded before RT-11a"


def main() -> int:
    changed = 0
    total = 0
    for path in sorted((ROOT / "corpus" / "golden").glob("*/*.json")):
        try:
            doc = json.loads(path.read_text())
        except Exception:  # noqa: BLE001
            continue
        if doc.get("schema") != "adytum.oracle.golden/v1":
            continue
        total += 1
        doc["schema"] = "adytum.oracle.golden/v2"
        if "source" not in doc:
            doc["source"] = {"kind": "self-recorded", "note": LEGACY_NOTE}
        path.write_text(json.dumps(doc, separators=(",", ":"), ensure_ascii=False) + "\n")
        changed += 1
    print(f"migrated {changed} of {total} v1 goldens to v2")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
