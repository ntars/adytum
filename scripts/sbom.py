#!/usr/bin/env python3
"""Generates a CycloneDX-style SBOM from Cargo.lock (MB-09).

Usage: python3 scripts/sbom.py [--out sbom.json]
"""
import argparse
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def parse_lock(text: str):
    pkgs = []
    cur = None
    for line in text.splitlines():
        line = line.strip()
        if line == "[[package]]":
            if cur:
                pkgs.append(cur)
            cur = {}
            continue
        if cur is None:
            continue
        m = re.match(r'^(\w+)\s*=\s*"([^"]*)"', line)
        if m:
            cur[m.group(1)] = m.group(2)
    if cur:
        pkgs.append(cur)
    return pkgs


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="")
    args = ap.parse_args()
    lock = (ROOT / "Cargo.lock").read_text()
    version = ""
    cargo = (ROOT / "Cargo.toml").read_text()
    m = re.search(r'^version = "([^"]+)"', cargo, re.M)
    if m:
        version = m.group(1)
    components = []
    for p in parse_lock(lock):
        name = p.get("name", "")
        ver = p.get("version", "")
        if not name:
            continue
        comp = {
            "type": "library",
            "name": name,
            "version": ver,
            "purl": f"pkg:cargo/{name}@{ver}",
        }
        if p.get("checksum"):
            comp["hashes"] = [{"alg": "SHA-256", "content": p["checksum"]}]
        components.append(comp)
    sbom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.4",
        "version": 1,
        "metadata": {
            "component": {"type": "application", "name": "adytum", "version": version},
            "tools": [{"name": "scripts/sbom.py"}],
        },
        "components": components,
    }
    text = json.dumps(sbom, indent=2)
    if args.out:
        pathlib.Path(args.out).write_text(text + "\n")
        print(f"sbom: {len(components)} components -> {args.out}")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
