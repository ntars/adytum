#!/usr/bin/env python3
"""Generate a minimal static documentation site (MB2-03).

Outputs docs/site/: index.html, pages/<name>.html (converted from the
markdown docs) and search.json (title/path/snippet for client-side search).
No network, no dependencies beyond the standard library.
"""
import html
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
SITE = DOCS / "site"


def md_to_html(text: str) -> str:
    """Very small markdown subset: headings, code fences, paragraphs, tables."""
    out = []
    in_code = False
    for line in text.splitlines():
        if line.startswith("```"):
            in_code = not in_code
            out.append("<pre><code>" if in_code else "</code></pre>")
            continue
        if in_code:
            out.append(html.escape(line))
            continue
        m = re.match(r"^(#{1,4})\s+(.*)$", line)
        if m:
            level = len(m.group(1))
            out.append(f"<h{level}>{html.escape(m.group(2))}</h{level}>")
        elif line.strip().startswith("|"):
            out.append(f"<p class='table'>{html.escape(line)}</p>")
        elif line.strip():
            out.append(f"<p>{html.escape(line)}</p>")
    return "\n".join(out)


def main() -> int:
    (SITE / "pages").mkdir(parents=True, exist_ok=True)
    pages = []
    for md in sorted(DOCS.rglob("*.md")):
        if "site" in md.parts:
            continue
        rel = md.relative_to(DOCS).as_posix()
        name = rel.replace("/", "_").removesuffix(".md") + ".html"
        text = md.read_text(errors="ignore")
        title = next((l.lstrip("# ").strip() for l in text.splitlines() if l.startswith("#")), rel)
        (SITE / "pages" / name).write_text(
            "<!doctype html><meta charset='utf-8'>"
            f"<title>{html.escape(title)}</title>\n{md_to_html(text)}\n"
        )
        pages.append({"title": title, "path": f"pages/{name}", "source": rel})
    (SITE / "search.json").write_text(json.dumps(pages, indent=2) + "\n")
    index = ["<!doctype html><meta charset='utf-8'><title>Adytum docs</title>",
             "<h1>Adytum documentation</h1>",
             "<input id='q' placeholder='search...' oninput='run()'>",
             "<ul id='list'>"]
    for p in pages:
        index.append(f"<li><a href='{p['path']}'>{html.escape(p['title'])}</a>"
                     f" <small>{html.escape(p['source'])}</small></li>")
    index.append("</ul><script>"
                 "let D=[];fetch('search.json').then(r=>r.json()).then(j=>D=j);"
                 "function run(){let q=document.getElementById('q').value.toLowerCase();"
                 "let L=document.getElementById('list');L.innerHTML='';"
                 "D.filter(p=>p.title.toLowerCase().includes(q)||p.source.toLowerCase().includes(q))"
                 ".forEach(p=>{let li=document.createElement('li');"
                 "li.innerHTML='<a href=\"'+p.path+'\">'+p.title+'</a>';L.appendChild(li);});}"
                 "</script>")
    (SITE / "index.html").write_text("\n".join(index) + "\n")
    print(f"docs site: {len(pages)} pages -> {SITE}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
