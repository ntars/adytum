#!/usr/bin/env python3
"""Build registry/index.json (+ tarballs) from packages/* (MB2-10).

Usage: python3 scripts/pkg_index.py
Output: registry/index.json, registry/tarballs/<name>-<version>.tgz
"""
import hashlib
import json
import pathlib
import tarfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
PKGS = ROOT / "packages"
OUT = ROOT / "registry"


def main() -> int:
    (OUT / "tarballs").mkdir(parents=True, exist_ok=True)
    packages: dict = {}
    for pkgdir in sorted(p for p in PKGS.iterdir() if p.is_dir()):
        meta_path = pkgdir / "adytum.json"
        if not meta_path.exists():
            continue
        meta = json.loads(meta_path.read_text())
        name = meta["name"]
        ver = meta["version"]
        tgz = OUT / "tarballs" / f"{name}-{ver}.tgz"
        with tarfile.open(tgz, "w:gz") as tf:
            tf.add(pkgdir, arcname=".")
        sha = hashlib.sha256(tgz.read_bytes()).hexdigest()
        packages.setdefault(name, {"versions": {}})["versions"][ver] = {
            "tarball": f"tarballs/{name}-{ver}.tgz",
            "sha256": sha,
            "description": meta.get("description", ""),
        }
    idx = {"schema": "adytum.pkgindex/v1", "packages": packages}
    (OUT / "index.json").write_text(json.dumps(idx, indent=2) + "\n")
    print(f"registry: {len(packages)} packages -> {OUT / 'index.json'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
