#!/usr/bin/env bash
# R5 blind-test regression assertions (92 defects: P/S/E/D waves).
# Usage: bash scripts/r5_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r5_regression: no adytum binary" >&2; exit 2; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fails=0
pass=0
check() { # check <id> <expected> <actual>
  local id="$1" exp="$2" got="$3"
  if [ "$exp" = "$got" ]; then
    pass=$((pass + 1))
  else
    echo "FAIL $id: expected [$exp] got [$got]" >&2
    fails=$((fails + 1))
  fi
}
ev() { "$bin" eval "$1" 2>&1; }
runfile() { "$bin" run "$1" 2>&1; }

# ---------------- P wave ----------------
out=$(ev "x=cat(1,[],1); y=cat(1,[],[1 2]); fprintf('%g %g %g\n', x, y(1), y(2));")
check P01 "1 1 2" "$out"

# ---------------- S wave: strings/regex/formatting ----------------
out=$(ev "s=regexp('a1b2c','\d','end'); fprintf('%d %d\n',s(1),s(2));")
check S08 "2 4" "$out"
out=$(ev "m=regexp('AbC','abc','match','ignorecase'); fprintf('%s\n',m{1}); r=regexprep('ABC','abc','x','ignorecase'); fprintf('%s\n',r);")
check S09 "$(printf 'AbC\nx')" "$out"
out=$(ev "s=sprintf('a\nb'); m1=regexp(s,'^b','match','lineanchors'); m2=regexp(s,'a.b','match','dotall'); fprintf('%d %d\n',numel(m1{1}),numel(m2{1}));")
check S10 "1 3" "$out"
out=$(ev "r=regexprep('a1b2c3','\d','#','once'); fprintf('%s\n',r);")
check S11 "a#b2c3" "$out"
out=$(ev "[c,m]=strsplit('abc','b'); fprintf('%s|%s mat=%s\n',c{1},c{2},m{1});")
check S12 "a|c mat=b" "$out"
out=$(ev "c=char('a','bcd'); fprintf('%d|%s|\n',size(c,2),c(1,:));")
check S13 "3|a  |" "$out"
out=$(ev "s=strvcat('a','bcd'); fprintf('%d %d %d / %d %d %d\n',s(1,1),s(1,2),s(1,3),s(2,1),s(2,2),s(2,3));")
check S14 "97 32 32 / 98 99 100" "$out"
out=$(ev "fprintf('[%s]\n',deblank('  hi  '));")
check S15 "[  hi]" "$out"
out=$(ev "c=strtrim(sprintf(' a \t\n')); fprintf('[%s] n=%d\n',c,numel(c));")
check S16 "[a] n=1" "$out"
out=$(ev "c=compose('%.2f',[1.234 5.678]); fprintf('%s|%s|%s|%d ',class(c),c{1},c{2},numel(c)); d=compose('%d-%d',3,4); fprintf('%s|%s\n',class(d),d);")
check S17 "cell|1.23|5.68|2 char|3-4" "$out"
out=$(ev "r=extractBetween('a[b]c[d]','[',']'); fprintf('%s|%s|%s|%d\n',class(r),r{1},r{2},numel(r));")
check S18 "cell|b|d|2" "$out"
out=$(ev "s=split(\"a,b,c\",','); fprintf('%d cls=%s v=%s\n',numel(s),class(s),s(2));")
check S19 "3 cls=string v=b" "$out"
out=$(ev "fprintf('%g %d\n',str2double('3+4i'),isnan(str2double('1,2')));")
check S20 "3 1" "$out"
out=$(ev "x=str2num('2+3*4'); fprintf('%d\n',x);")
check S21 "14" "$out"
out=$(ev "fprintf('%c','a'); s=sprintf('%c-%c','a',98); fprintf('|%d\n',double(s(1)));")
check S49 "a|97" "$out"

# ---------------- S wave: language/scope/errors ----------------
cat > "$tmp/s02.m" <<'M'
classdef PB < PA
  methods
    function r=who(obj)
      r=[who@PA(obj) '-child'];
    end
  end
end
classdef PA
  methods
    function r=who(obj)
      r='parent';
    end
  end
end
b = PB();
disp(b.who());
M
out=$(runfile "$tmp/s02.m")
check S02 "parent-child" "$out"
cat > "$tmp/s03.m" <<'M'
function show(a)
  fprintf('[%s]', inputname(1));
end
x = 42;
show(x);
show(7);
fprintf('\n');
M
out=$(runfile "$tmp/s03.m")
check S03 "[x][]" "$out"
out=$(ev "try, eval('error(''X:x'',''bad'')'); fprintf('after;'); catch e, fprintf('caught;'); end")
check S04 "caught;" "$out"
out=$(ev "qa=5; v=evalin('caller','qa'); fprintf('v=%g\n', v);")
check S05a "v=5" "$out"
cat > "$tmp/s05b.m" <<'M'
function t_s05b()
  assignin('base','BV',11);
  v = evalin('base','BV');
  fprintf('v=%g\n', v);
end
M
out=$(runfile "$tmp/s05b.m")
check S05b "v=11" "$out"
out=$(ev "warning('off','all'); warning('W:a','one'); [m,id]=lastwarn; [m2,id2]=lastwarn; fprintf('1=[%s] 2=[%s]\n', m, m2);")
check S06 "1=[one] 2=[]" "$out"
out=$(ev "warning('off','all'); st=warning('query','W:x'); fprintf('%s\n',st.state);")
check S07 "off" "$out"
cat > "$tmp/s50.m" <<'M'
function t_s50()
  fprintf('%d %d', counter(), counter());
  clear counter
  fprintf(' %d\n', counter());
end
function r = counter()
  persistent n
  if isempty(n), n=0; end
  n = n + 1;
  r = n;
end
M
out=$(runfile "$tmp/s50.m")
check S50 "1 2 1" "$out"

echo "r5_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
