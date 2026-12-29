#!/usr/bin/env python3
"""Validates the packaging recipes under packaging/ (MB-05)."""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REQUIRED = {
    "packaging/homebrew/adytum.rb": ["class Adytum", "version \"", "license \"MIT\"", "adytum-"],
    "packaging/winget/adytum.yaml": ["PackageIdentifier", "PackageVersion", "InstallerUrl", "License"],
    "packaging/scoop/adytum.json": ["version", "url", "hash", "license"],
    "packaging/debian/control": ["Package: adytum", "Version:", "License", "Description"],
    "packaging/rpm/adytum.spec": ["Name:", "Version:", "%files", "%{_bindir}/adytum"],
    "Dockerfile": ["FROM ", "cargo build --release", "ENTRYPOINT"],
}

def main() -> int:
    errors = []
    for rel, needles in REQUIRED.items():
        p = ROOT / rel
        if not p.exists():
            errors.append(f"missing {rel}")
            continue
        text = p.read_text()
        for n in needles:
            if n not in text:
                errors.append(f"{rel}: missing '{n}'")
    try:
        json.loads((ROOT / "packaging/scoop/adytum.json").read_text())
    except Exception as e:  # noqa: BLE001
        errors.append(f"scoop json invalid: {e}")
    for e in errors:
        print("FAIL", e)
    print(f"packaging check: {len(REQUIRED)} files, {len(errors)} problems")
    return 1 if errors else 0

if __name__ == "__main__":
    sys.exit(main())
