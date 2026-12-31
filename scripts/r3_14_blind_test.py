#!/usr/bin/env python3
"""R3-14: fresh independent blind test.

Generates 200 deterministic expressions (arithmetic, builtins, matrices,
logical/string) with closed-form truth, plus 30 realistic `.m` scripts with
expected outputs. Runs the release binary and reports any silent wrong value
or panic. `--probe-inject` flips one expected value to prove the test fails
when a wrong value is injected.
"""
import os
import math
import random
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BIN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("-") else str(ROOT / "target" / "release" / "adytum")
PROBE = "--probe-inject" in sys.argv

def run_eval(code: str):
    p = subprocess.run([BIN, "eval", code], capture_output=True, text=True, timeout=20)
    return p

def num_tokens(text: str):
    out = []
    for tok in text.replace("\n", " ").replace("ans =", " ").split():
        try:
            out.append(float(tok))
        except ValueError:
            pass
    return out

def check_expr(idx, code, expected, tol=1e-9):
    """expected: float or list[float]"""
    p = run_eval(code)
    if p.returncode != 0 or "panic" in (p.stdout + p.stderr):
        return f"expr #{idx} failed rc={p.returncode}: {code!r} err={p.stderr[:120]}"
    toks = num_tokens(p.stdout)
    if isinstance(expected, (list, tuple)):
        if len(toks) < len(expected):
            return f"expr #{idx} got {toks}, expected {expected}: {code!r}"
        got = toks[: len(expected)]
        if any(abs(g - e) > tol * max(1.0, abs(e)) for g, e in zip(got, expected)):
            return f"expr #{idx} got {got}, expected {expected}: {code!r}"
    else:
        if not toks:
            return f"expr #{idx} no numeric output: {code!r}"
        g = toks[0]
        if abs(g - expected) > tol * max(1.0, abs(expected)):
            return f"expr #{idx} got {g}, expected {expected}: {code!r}"
    return None

def main() -> int:
    rnd = random.Random(20261231)
    failures = []
    # 1) 200 generated expressions
    count = 0
    # arithmetic integer expressions (60)
    for i in range(60):
        a, b, c = rnd.randint(-9, 9), rnd.randint(1, 9), rnd.randint(-5, 5)
        op = rnd.choice(["+", "-", "*"])
        if op == "+":
            val = a + b * c
            expr = f"{a} + {b} * {c}"
        elif op == "-":
            val = a - b * c
            expr = f"{a} - {b} * {c}"
        else:
            val = a * b + c
            expr = f"{a} * {b} + {c}"
        code = f"x = {expr}; fprintf('%.17g\\n', x);"
        if PROBE and i == 0:
            val = val + 12345
        err = check_expr(count, code, float(val)); count += 1
        if err: failures.append(err)
    # float / division (40)
    for i in range(40):
        a = rnd.uniform(-5.0, 5.0)
        b = rnd.choice([-4.0, -2.0, -1.0, 1.0, 2.0, 4.0])
        val = a / b + 0.5
        code = f"x = ({a!r}) / ({b!r}) + 0.5; fprintf('%.17g\\n', x);"
        err = check_expr(count, code, val); count += 1
        if err: failures.append(err)
    # math builtins (50)
    funcs = ["sin", "cos", "tan", "exp", "log", "sqrt", "abs", "floor", "ceil", "round"]
    for i in range(50):
        f = funcs[i % len(funcs)]
        x = rnd.uniform(0.2, 1.4) if f in ("log", "sqrt") else rnd.uniform(-2.0, 2.0)
        if f == "sqrt": x = abs(x) + 0.1
        val = {"sin": math.sin, "cos": math.cos, "tan": math.tan, "exp": math.exp,
               "log": math.log, "sqrt": math.sqrt, "abs": abs, "floor": math.floor,
               "ceil": math.ceil, "round": lambda v: math.floor(v + 0.5) if v >= 0 else math.ceil(v - 0.5)}[f](x)
        code = f"fprintf('%.17g\\n', {f}({x!r}));"
        err = check_expr(count, code, float(val), tol=1e-8); count += 1
        if err: failures.append(err)
    # matrix reductions / small ops (30)
    for i in range(30):
        a = rnd.randint(1, 5); b = rnd.randint(1, 5)
        vals = [rnd.randint(-4, 8) for _ in range(6)]
        code = f"A = reshape({vals}, 2, 3); fprintf('%.17g\\n', sum(A(:)) + numel(A) + max(A(:)) - min(A(:)));"
        val = sum(vals) + 6 + max(vals) - min(vals)
        err = check_expr(count, code, float(val)); count += 1
        if err: failures.append(err)
    # logical / comparisons / string (20)
    for i in range(20):
        a, b = rnd.randint(-5, 5), rnd.randint(-5, 5)
        op = rnd.choice([">", "<", ">=", "<=", "==", "~="])
        py_op = {"~=": "!="}.get(op, op)
        expected = float(eval(f"{a} {py_op} {b}"))
        code = f"fprintf('%.17g\\n', double({a} {op} {b}));"
        err = check_expr(count, code, expected); count += 1
        if err: failures.append(err)

    # 2) 30 realistic scripts
    scripts = [
        ("sum1", "s=0; for k=1:10; s=s+k; end; disp(s);", "55"),
        ("fact5", "p=1; for k=2:5; p=p*k; end; disp(p);", "120"),
        ("fib10", "a=0; b=1; for k=1:10; t=a+b; a=b; b=t; end; disp(a);", "55"),
        ("veceven", "v=1:10; w=v(mod(v,2)==0); disp(numel(w));", "5"),
        ("vecsum", "v=[1 2 3 4 5]; disp(sum(v.*v));", "55"),
        ("strjoin", "s={'a','b','c'}; disp(strjoin(s,'-'));", "a-b-c"),
        ("upper", "disp(upper('abc'));", "ABC"),
        ("strlen", "disp(strlength('hello world'));", "11"),
        ("sortv", "disp(sort([3 1 2]));", "1  2  3"),
        ("findv", "disp(find([0 1 0 1]));", "2  4"),
        ("matmul", "A=[1 2;3 4]; B=[2 0;0 2]; disp(sum(sum(A*B)));", "20"),
        ("many", "v=1:20; disp(sum(v(v>10)));", "155"),
        ("branch", "x=0; if 3>2; x=7; else; x=9; end; disp(x);", "7"),
        ("while1", "k=0; while k<5; k=k+1; end; disp(k);", "5"),
        ("nested", "s=0; for i=1:3; for j=1:3; s=s+i*j; end; end; disp(s);", "36"),
        ("funcdef", "disp(f(4));\nfunction y=f(x)\n y=x*x+1;\nend", "17"),
        ("minmax", "disp(max([1 5 3]) - min([1 5 3]));", "4"),
        ("meanv", "disp(mean([2 4 6]));", "4"),
        ("absval", "disp(abs(-3.5));", "3.5000"),
        ("modv", "disp(mod(17,5));", "2"),
        ("numelc", "c={1,2,3}; disp(numel(c));", "3"),
        ("cellidx", "c={'a','b'}; disp(c{2});", "b"),
        ("structf", "s.a=3; s.b=4; disp(s.a*s.b);", "12"),
        ("isemptyv", "disp(double(isempty([])));", "1"),
        ("anyv", "disp(any([0 0 1]));", "1"),
        ("allv", "disp(all([1 1 0]));", "0"),
        ("prodv", "disp(prod([1 2 3 4]));", "24"),
        ("cumsumv", "disp(cumsum([1 2 3]));", "1  3  6"),
        ("endidx", "v=[4 5 6]; disp(v(end));", "6"),
        ("linsp", "disp(linspace(0,1,3));", "0.0000  0.5000  1.0000"),
    ]
    tmp = tempfile.mkdtemp(prefix="adt-r314-")
    for name, src, expected in scripts:
        path = Path(tmp) / f"{name}.m"
        path.write_text(src + "\n")
        p = subprocess.run([BIN, "run", str(path)], capture_output=True, text=True, timeout=20)
        out = p.stdout.strip()
        if p.returncode != 0 or "panic" in (out + p.stderr):
            failures.append(f"script {name} rc={p.returncode}: {p.stderr[:120]}")
            continue
        exp = expected
        if PROBE and name == "sortv":
            exp = "3 2 1"
        if out != exp:
            failures.append(f"script {name} got {out!r}, expected {exp!r}")
    if failures:
        print(f"blind_test: FAIL ({len(failures)} failures, {count} exprs + {len(scripts)} scripts)")
        for f in failures[:10]:
            print("  ", f)
        return 1
    print(f"blind_test: ok ({count} exprs + {len(scripts)} scripts, 0 silent-wrong, 0 panic)")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
