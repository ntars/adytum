#!/usr/bin/env python3
"""Self-contained fuzz smoke driver (MB-09): random inputs must not crash.

Modes (each runs --iters cases):
  parser  - random token soup through `adytum parse`
  eval    - random short programs through `adytum run` (2 s timeout)
  formats - random bytes through `adytum formats inspect`

Exit codes 0/1 are valid outcomes; negative (signal) or >=2 or timeout counts
as a crash.

Usage: python3 scripts/fuzz_smoke.py [--iters 50] [--seed 1] [--bin PATH]
"""
import argparse
import pathlib
import random
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent

TOKENS = ["x", "y", "1", "2.5", "(", ")", "[", "]", "{", "}", "+", "-", "*", "/",
          "=", ";", ",", ":", "'", "%", "for", "if", "end", "while", "function",
          "return", "disp", "1:10", "'abc'", '"abc"', "==", "&&", "||", ".", "..."]

def gen_parser(rng):
    n = rng.randint(1, 12)
    return " ".join(rng.choice(TOKENS) for _ in range(n))

def gen_eval(rng):
    kind = rng.randint(0, 3)
    if kind == 0:
        return f"x = {rng.randint(-9,9)} {rng.choice('+-*/')} {rng.randint(1,9)};"
    if kind == 1:
        return f"for k = 1:{rng.randint(0,5)}; x = k; end"
    if kind == 2:
        return f"A = zeros(1,{rng.randint(1,5)}); A({rng.randint(1,5)}) = 1;"
    return "".join(rng.choice(TOKENS) for _ in range(rng.randint(1, 8)))

def gen_formats(rng):
    return bytes(rng.randrange(256) for _ in range(rng.randint(0, 64)))

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--iters", type=int, default=50)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--bin", default="")
    args = ap.parse_args()
    binary = args.bin
    if not binary:
        for cand in ["target/release/adytum", "target/debug/adytum"]:
            if (ROOT / cand).exists():
                binary = str(ROOT / cand)
                break
    if not binary:
        print("fuzz_smoke: no adytum binary", file=sys.stderr)
        return 2
    rng = random.Random(args.seed)
    runs = 0
    crashes = 0
    with tempfile.TemporaryDirectory() as td:
        tmp = pathlib.Path(td)
        plan = [("parser", gen_parser, "parse", ".m"),
                ("eval", gen_eval, "run", ".m"),
                ("formats", gen_formats, "formats", ".bin")]
        for name, gen, mode, ext in plan:
            for i in range(args.iters):
                payload = gen(rng)
                path = tmp / f"{name}_{i}{ext}"
                if isinstance(payload, bytes):
                    path.write_bytes(payload)
                else:
                    path.write_text(payload)
                if mode == "parse":
                    cmd = [binary, "parse", str(path)]
                elif mode == "run":
                    cmd = [binary, "run", str(path)]
                else:
                    cmd = [binary, "formats", "inspect", str(path)]
                runs += 1
                try:
                    proc = subprocess.run(cmd, capture_output=True, timeout=2)
                    rc = proc.returncode
                except subprocess.TimeoutExpired:
                    print(f"TIMEOUT {name}/{i}: {payload!r}")
                    crashes += 1
                    continue
                if rc not in (0, 1):
                    print(f"CRASH {name}/{i} rc={rc}: {payload!r}")
                    crashes += 1
    print(f"fuzz smoke: {runs} runs, {crashes} crashes")
    return 0 if crashes == 0 else 1

if __name__ == "__main__":
    sys.exit(main())
