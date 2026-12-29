#!/usr/bin/env python3
"""Smoke checks for editors/vscode (MB2-04): manifest/snippets/grammar/extension
and the packaged .vsix."""
import json
import pathlib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
VS = ROOT / "editors" / "vscode"


def main() -> int:
    pkg = json.loads((VS / "package.json").read_text())
    assert pkg["contributes"]["languages"][0]["id"] == "adytum", "language id"
    snips = json.loads((VS / "snippets" / "adytum.json").read_text())
    assert len(snips) >= 10, f"snippets {len(snips)} < 10"
    gram = json.loads((VS / "syntaxes" / "adytum.tmLanguage.json").read_text())
    assert gram["scopeName"] == "source.adytum"
    ext = (VS / "extension.js").read_text()
    assert "lsp" in ext and "LanguageClient" in ext, "extension lacks LSP client"
    assert "adytum.runFile" in ext, "extension lacks run command"
    vsix = VS / f"{pkg['name']}-{pkg['version']}.vsix"
    assert vsix.exists(), f"missing {vsix} (run scripts/package_vsix.py)"
    with zipfile.ZipFile(vsix) as z:
        names = z.namelist()
    assert "extension.vsixmanifest" in names and "extension/extension.js" in names
    print(
        f"vscode smoke: ok ({len(snips)} snippets, vsix {vsix.stat().st_size} bytes)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
