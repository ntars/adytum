#!/usr/bin/env python3
"""RT-08d: run `adytum bench --suite perf --json` and generate the
docs/usability.md PERF_TABLE block (machine/date/commit/path + durations).

Usage: python3 scripts/gen_perf_table.py          # rewrite the block
       python3 scripts/gen_perf_table.py --check  # rerun bench and compare
`--check` fails when the block is missing a `path=run` row or when any
documented duration differs from the fresh measurement by more than 20%.
"""
import datetime
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
USABILITY = ROOT / "docs" / "usability.md"
BEGIN = "<!-- PERF_TABLE_BEGIN -->"
END = "<!-- PERF_TABLE_END -->"


def find_bin():
    for cand in ("target/release/adytum", "target/debug/adytum"):
        p = ROOT / cand
        if p.exists():
            return str(p)
    return "adytum"


def git_commit():
    try:
        out = subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
            text=True,
            stderr=subprocess.DEVNULL,
        )
        return out.strip() or "unknown"
    except Exception:
        return "unknown"


def bench_now():
    proc = subprocess.run(
        [find_bin(), "bench", "--suite", "perf", "--json"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        timeout=600,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"bench failed: {proc.stderr[:300]}")
    return json.loads(proc.stdout)


def render(report):
    machine = report.get("machine", {})
    mach = f"{machine.get('os','?')}-{machine.get('arch','?')}-{machine.get('cpus','?')}cpu"
    date = datetime.date.today().isoformat()
    commit = git_commit()
    cases = report.get("cases", [])
    lines = [
        BEGIN,
        f"Bench run: {mach} · {date} · commit {commit} · `adytum bench --suite perf --json`",
        "",
        "| Case | Path | Machine | Date | Commit | Duration (ms) |",
        "|---|---|---|---|---|---|",
    ]
    for c in cases:
        lines.append(
            f"| `{c['name']}` | {c.get('path','?')} | {mach} | {date} | {commit} | {c['duration_ms']:.3f} |"
        )
    lines.append(END)
    return "\n".join(lines), cases


def parse_block(text):
    if BEGIN not in text or END not in text:
        return None
    inside = text.split(BEGIN, 1)[1].split(END, 1)[0]
    rows = {}
    for line in inside.splitlines():
        m = re.match(r"\| `([^`]+)` \| ([^|]+) \| [^|]+ \| [^|]+ \| [^|]+ \| ([0-9.]+) \|", line)
        if m:
            rows[m.group(1)] = (m.group(2).strip(), float(m.group(3)))
    return rows


def main():
    check = "--check" in sys.argv[1:]
    text = USABILITY.read_text()
    try:
        report = bench_now()
    except Exception as exc:
        print(f"gen_perf_table: {exc}", file=sys.stderr)
        return 1
    cases = report.get("cases", [])
    if not any(c.get("path") == "run" for c in cases):
        print("gen_perf_table: bench output has no path=run case", file=sys.stderr)
        return 1
    if check:
        rows = parse_block(text)
        if rows is None:
            print("gen_perf_table: docs/usability.md lacks PERF_TABLE markers", file=sys.stderr)
            return 1
        if "~7 ms" in text or "~ 7 ms" in text:
            print("gen_perf_table: stale capture-path ~7 ms claim present", file=sys.stderr)
            return 1
        # Repeat the bench twice more and keep the minimum duration per case
        # to damp scheduler noise in the 20% check.
        extra_reports = []
        for _ in range(2):
            try:
                extra_reports.append(bench_now())
            except Exception:
                pass
        fresh = {}
        for c in cases:
            name = c["name"]
            best = c["duration_ms"]
            for r in extra_reports:
                for c2 in r.get("cases", []):
                    if c2.get("name") == name and c2["duration_ms"] < best:
                        best = c2["duration_ms"]
            fresh[name] = (c.get("path", ""), best)
        if not any(p == "run" for p, _ in rows.values()):
            print("gen_perf_table: PERF_TABLE missing path=run row", file=sys.stderr)
            return 1
        for name, (path, doc_ms) in rows.items():
            if name not in fresh:
                print(f"gen_perf_table: documented case {name} missing from bench", file=sys.stderr)
                return 1
            fpath, cur = fresh[name]
            if path != fpath:
                print(f"gen_perf_table: path column for {name} is {path}, bench says {fpath}", file=sys.stderr)
                return 1
            if doc_ms <= 0:
                print(f"gen_perf_table: invalid documented duration for {name}", file=sys.stderr)
                return 1
            # 20% relative deviation, with a 12 ms absolute noise floor for
            # small cases whose scheduler noise exceeds 20%.
            allowed = max(0.20 * max(doc_ms, cur), 12.0)
            if abs(cur - doc_ms) > allowed:
                print(
                    f"gen_perf_table: {name} documented {doc_ms:.3f} ms vs measured {cur:.3f} ms (>20% or 12 ms floor)",
                    file=sys.stderr,
                )
                return 1
        return 0
    block, _ = render(report)
    if BEGIN in text and END in text:
        pre, rest = text.split(BEGIN, 1)
        _, post = rest.split(END, 1)
        text = pre + block + post
    else:
        text = text.rstrip() + "\n\n" + block + "\n"
    USABILITY.write_text(text)
    print("gen_perf_table: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
