#!/usr/bin/env python3
"""Parse-only sampling of external `.m` files (no files copied into the repo).

Normalises Octave-only `#` comments to `%` in memory, then runs
`adytum parse --json` on a deterministic sample. Writes only aggregate
statistics (counts/error codes), never source code.
"""
import argparse, json, random, subprocess, sys, tempfile
from pathlib import Path

def normalise(text: str) -> str:
    # Replace Octave `#` comments with `%` comments line by line, skipping
    # lines whose first non-space char is already `%`.
    out = []
    for line in text.splitlines(keepends=True):
        quote = None
        chars = []
        i = 0
        while i < len(line):
            ch = line[i]
            if quote:
                if ch == '\\' and i + 1 < len(line):
                    chars.append(ch)
                    chars.append(line[i + 1])
                    i += 2
                    continue
                if ch == quote:
                    quote = None
                chars.append(ch)
            else:
                if ch in ("'", '"'):
                    quote = ch
                    chars.append(ch)
                elif ch == '#':
                    chars.append('%')
                elif ch == '!':
                    chars.append('~')
                else:
                    chars.append(ch)
            i += 1
        out.append(''.join(chars))
    text = ''.join(out)
    # Octave block-closing keyword aliases -> MATLAB `end` (outside strings).
    import re
    text = re.sub(r'(?m)^(\s*)(endif|endfor|endwhile|endfunction|endswitch|end_try_catch|end_unwind_protect)\b', r'\1end', text)
    return text

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--dir', required=True, help='directory containing .m files')
    ap.add_argument('--binary', default='./target/debug/adytum')
    ap.add_argument('--sample', type=int, default=150)
    ap.add_argument('--seed', type=int, default=20261223)
    ap.add_argument('--out', help='optional JSON report path')
    args = ap.parse_args()
    files = sorted(Path(args.dir).rglob('*.m'))
    if not files:
        print('no .m files found', file=sys.stderr)
        return 1
    random.seed(args.seed)
    sample = random.sample(files, min(args.sample, len(files)))
    ok = 0
    codes = {}
    for f in sample:
        try:
            text = normalise(f.read_text(errors='replace'))
        except OSError:
            continue
        with tempfile.NamedTemporaryFile('w', suffix='.m', delete=False) as tmp:
            tmp.write(text)
            tmp_path = tmp.name
        try:
            p = subprocess.run([args.binary, 'parse', tmp_path, '--json'],
                               capture_output=True, text=True)
        finally:
            Path(tmp_path).unlink(missing_ok=True)
        try:
            d = json.loads(p.stdout)
        except Exception:
            codes['NONJSON'] = codes.get('NONJSON', 0) + 1
            continue
        if d.get('ast_ok'):
            ok += 1
        else:
            for diag in d.get('diagnostics', [])[:1]:
                c = diag.get('code', '?')
                codes[c] = codes.get(c, 0) + 1
    report = {
        'source_dir': args.dir,
        'total_files': len(files),
        'sample_size': len(sample),
        'seed': args.seed,
        'parsed_ok': ok,
        'parse_rate': round(ok / len(sample), 4) if sample else 0.0,
        'error_codes': dict(sorted(codes.items(), key=lambda x: -x[1])),
    }
    print(json.dumps(report, indent=2))
    if args.out:
        Path(args.out).write_text(json.dumps(report, indent=2) + '\n')
    return 0

if __name__ == '__main__':
    raise SystemExit(main())
