#!/usr/bin/env bash
# R3-05: run malformed/edge eval snippets; no Rust panic may escape.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/debug/adytum}"
[ -x "$bin" ] || bin="target/release/adytum"
[ -x "$bin" ] || { echo "panic_scan: no adytum binary" >&2; exit 2; }
python3 - "$bin" << 'PY'
import subprocess, sys, resource
binary = sys.argv[1]
snippets = []
for idx in ["0", "-1", "4", "99", "1.5", "NaN", "Inf", "1+1i"]:
    snippets.append(f"x=[1 2 3]; disp(x({idx}))")
for a, b in [("[1 2]", "[1 2 3]"), ("[1;2]", "[1;2;3]"), ("[1 2;3 4]", "[1 2 3 4]")]:
    snippets.append(f"disp({a}+{b})")
    snippets.append(f"disp({a}*{b})")
snippets.extend([
    "reshape(1:5,2,3)", "reshape(1:6,2,4)", "reshape(1:3,0,2)", "reshape([],3,1)",
    "zeros(2,3)+ones(3,2)", "eye(2)*[1 2 3]", "cat(1,[1 2],[1 2 3])",
    "cat(2,[1;2],[1;2;3])", "horzcat([1 2],[1 2 3])", "vertcat([1;2],[1;2;3])",
    "cell2mat({[1 2],[3 4 5];[6 7],[8 9]})", "cell2mat({[1;2],[3];[4 5],[6]})",
    "cell2mat({[1 2;3 4],[1]})", "cell2mat({1,'a'})", "cell2mat(5)",
    "cell2mat({[],[1 2]})", "cell2mat({[];[]})", "cell2mat({[1],[2 3]})",
    "[{'a'},1]", "[{'a'},'bc']", "{1,2}+1", "cellfun(@(x)x+1,{1,'a'})",
    "strrep(1,2,3)", "regexp('abc','(')", "regexp(1,'a')", "regexp('abc','a','bad')",
    "strsplit(1,2)", "strjoin(1)", "sscanf(1,2)", "sprintf('%d','a')",
    "sprintf('%d',[1 2],3)", "str2func('@@')", "str2func('1bad')",
    "feval(1)", "feval('nosuch_fn',1)", "eval('(')", "eval('1+')", "eval('a=1;b=2')",
    "struct('a')", "struct(1,2)", "fieldnames(1)", "x=1; x.y", "x=1; x(1).y",
    "x=struct('a',1); x(2).a", "x=struct('a',1); x.a(5)", "x=struct('a',1); x(2)",
    "x=[]; x(1)", "x=''; x(1)", "x=cell(1,2); x{3}", "x=cell(1,2); x{0}",
    "x={1,2}; x{1}(3)", "x={1,2}; x{1}+x{2}", "x=[1 2 3]; x(1)=[];",
    "x=1:5; x([1 99])", "x=1:5; x([true false])", "x=1:5; x(2)=[]",
    "zeros(-1)", "ones(-2,3)", "eye(-1)", "linspace(1,2,-1)", "repmat([1 2],-1,2)",
    "repmat([1 2],2.5,2)", "ndims()", "size(1,0)", "size(1,-1)", "numel(1,2,3)",
    "diag([1 2],99)", "inv(ones(2,3))", "inv([1 2;2 4])", "pinv(ones(0,0))",
    "det(1)", "eig([1 2])", "eig(1)", "svd(1)", "qr(ones(2,3))", "lu(1)",
    "chol([1 2;2 1])", "sqrtm(1)", "expm(1)", "logm(1)", "poly([1 2])",
    "roots(0)", "fzero(@(x)x^2+1,[0 1])", "integral(@(x)x,1)", "quad(@(x)x,0)",
    "ode45(@(t,y)y,[0 1],1)", "interp1([1 2],[3 4],5)", "interp1(1,2,3)",
    "mod(1,0)", "rem(1,0)", "1/0", "0/0", "mod([1 2],[0 0])", "gcd(1.5,2)",
    "factorial(-1)", "nchoosek(2,5)", "primes(-1)",
    "perms(1)", "dec2bin(-1)", "hex2dec('zz')", "bin2dec('22')",
    "datetime('bad-date')", "datetime(2026,13,1)", "datetime(2026,2,30)",
    "datenum('x')", "datevec('x')", "datestr(1,'badfmt')", "datestr(1,999)",
    "readtable('/no/such/file.csv')", "writetable(1,'/tmp/x.csv')",
    "readmatrix('/no/such/file.csv')", "jsondecode('{bad')", "jsonencode(figure())",
    "fopen('/no/such/dir/x','r')", "fclose(-1)", "fread(999,10)", "fprintf(999,'x')",
    "set(',')", "get(1)", "isprop(1,'x')", "methods(1)", "properties(1)",
    "MException(1,2,3)", "throw(1)", "rethrow(1)", "lasterr(1,2)",
    "sort({1,2})", "sort([1+1i 2-1i],'bogus')", "unique({1,2})",
    "ismember(1,{1,2})", "setdiff({1,2},{1})", "intersect('a',1)",
    "table([1;2],[1;2;3])", "table(1,'VariableNames',{'a','b'})",
    "table('A',[1;2])", "t=table([1;2]); t(99,:)", "t=table([1;2]); t.X",
    "containers.Map(1,2)", "containers.Map({'a'},{1,2})",
    "categorical([1 2])", "categorical({'a'}, {'b'})",
    "strsplit('a',{1})", "strjoin({'a'},1)", "pad('a',-1)", "pad(1,2)",
    "fliplr(1)", "flipud(1)", "rot90(1,2)", "flip(1,3)",
    "sort(1,2,3)", "sortrows(1,2,3)", "nchoosek([1 2 3],2)",
    "fmincon(@(x)x,1,1)", "quadprog(1,1,1,1,1,1,1,1,1)",
    "syms=x", "parfor 1", "function", "end", "if", "for", "[", "]",
    "a=1; global a; disp(a)", "persistent x", "clear -bogus",
    "x=containers.Map({'a'},{1}); x('missing')", "x=containers.Map({'a'},{1}); x.keys(2)",
    "setfield(1,'a',2)", "getfield(1,'a')", "struct2cell(1)", "cell2struct(1,2)",
    "cell2mat({[1;2],[3 4]})", "cell2mat({[1 2;3 4],[1;2]})",
    "m=magic(3); m(4,1)", "m=magic(3); m(0,1)", "m=magic(3); m(1.5,1)",
    "m=magic(3); m([1 2],[1 2 3])", "m=magic(3); m(1,1,1)",
    "strrep('abc','','x')", "regexprep('abc','(','x')", "regexp('abc','a+','names')"
])
seen = set()
uniq = []
for s in snippets:
    if s not in seen:
        seen.add(s)
        uniq.append(s)
# pad to ~120 by simple value variations if needed
variants = []
for v in ["0", "-1", "999", "NaN", "Inf"]:
    for t in ["[1 2 3](%s)", "ones(2,2)(%s,1)", "'abc'(%s)"]:
        variants.append(t % v)
for s in variants:
    if s not in seen:
        seen.add(s); uniq.append(s)
snippets = uniq
print(f"panic_scan: {len(snippets)} snippets")
bad = 0
for i, s in enumerate(snippets):
    try:
        def limit():
            try:
                resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
            except Exception:
                pass
        p = subprocess.run([binary, "eval", s], capture_output=True, text=True, timeout=3, preexec_fn=limit)
    except subprocess.TimeoutExpired:
        print(f"TIMEOUT #{i}: {s}")
        bad += 1
        continue
    out = p.stdout + p.stderr
    if p.returncode not in (0, 1, 2) or "panicked at" in out:
        print(f"PANIC #{i} rc={p.returncode}: {s}\n{out[:200]}")
        bad += 1
if bad:
    print(f"panic_scan: FAIL ({bad}/{len(snippets)})")
    sys.exit(1)
print(f"panic_scan: ok ({len(snippets)} snippets)")
PY
