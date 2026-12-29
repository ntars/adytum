#!/usr/bin/env python3
"""Package editors/vscode into a .vsix (zip) without vsce (MB2-04).

Usage: python3 scripts/package_vsix.py [output-dir]
Writes <vscode>/adytum-m-<version>.vsix containing extension/... plus
extension.vsixmanifest and [Content_Types].xml.
"""
import json
import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
VSCODE = ROOT / "editors" / "vscode"
FILES = [
    "package.json",
    "extension.js",
    "language-configuration.json",
    "README.md",
    "snippets/adytum.json",
    "syntaxes/adytum.tmLanguage.json",
]


def main() -> int:
    pkg = json.loads((VSCODE / "package.json").read_text())
    name = f"{pkg['name']}-{pkg['version']}.vsix"
    out_dir = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else VSCODE
    out = out_dir / name
    manifest = f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id="{pkg['name']}" Version="{pkg['version']}" Publisher="{pkg['publisher']}"/>
    <DisplayName>{pkg['displayName']}</DisplayName>
    <Description xml:space="preserve">{pkg['description']}</Description>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
  </Assets>
</PackageManifest>"""
    content_types = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension=".json" ContentType="application/json"/>
  <Default Extension=".js" ContentType="application/javascript"/>
  <Default Extension=".vsixmanifest" ContentType="text/xml"/>
  <Default Extension=".md" ContentType="text/markdown"/>
</Types>"""
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("extension.vsixmanifest", manifest)
        z.writestr("[Content_Types].xml", content_types)
        for rel in FILES:
            z.write(VSCODE / rel, f"extension/{rel}")
    print(f"vsix: {out} ({out.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
