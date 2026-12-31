#!/usr/bin/env bash
# R4 blind-test regression assertions (73 defects: P/S/E/D waves).
# Usage: bash scripts/r4_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r4_regression: no adytum binary" >&2; exit 2; }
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
cat > "$tmp/p01.m" <<'M'
switch 1
  otherwise
    x = 1;
end
for i = 1:3
  if i == 2
    break;
  end
end
fprintf('done\n');
M
check P01 "done" "$(runfile "$tmp/p01.m")"
out=$(timeout 15 "$bin" eval "fprintf('v=%.6f\n', integral(@(x) exp(-x),0,Inf));" 2>&1)
check P02 "v=1.000000" "$out"
out=$(timeout 15 "$bin" eval "fprintf('v=%.5f\n', integral(@(x) exp(-x.^2),-Inf,Inf));" 2>&1)
check E17 "v=1.77245" "$out"

# ---------------- S wave ----------------
out=$(ev "a=false; r=7; r = a && true; fprintf('r=%d\n', r);")
check S01 "r=0" "$out"

# ---------------- S wave part 1 ----------------
out=$(ev "c={10,20,30}; x=c(2); fprintf('cls=%s iscell=%d\n', class(x), iscell(x));")
check S02 "cls=cell iscell=1" "$out"
out=$(ev "A=ones(2,1,3); B=squeeze(A); fprintf('%dx%d\n', size(B,1), size(B,2));")
check S03 "2x3" "$out"
out=$(ev "A=sum(ones(0,3),1); fprintf('s1=%dx%d ', size(A,1),size(A,2)); B=sum(ones(0,3),2); fprintf('s2=%dx%d ', size(B,1),size(B,2)); C=mean(ones(0,3),1); fprintf('m=%dx%d\n', size(C,1),size(C,2));")
check S04 "s1=1x3 s2=0x1 m=1x3" "$out"
out=$(ev "fprintf('%g %g %g\n', mod(5,0), rem(5,0), mod(-5,0));")
check S05 "5 5 -5" "$out"
out=$(ev "x=bitshift(uint8(255),1); fprintf('%s:%g\n', class(x), x);")
check S06a "uint8:254" "$out"
out=$(ev "x=bitshift(int8(100),1); fprintf('%s:%g\n', class(x), x);")
check S06b "int8:127" "$out"
out=$(ev "x=intmax('int8'); fprintf('%s:%g add=%g\n', class(x), x, x+1);")
check S07 "int8:127 add=127" "$out"
out=$(ev "warning('W:x','val=%d',5); [m,id]=lastwarn; fprintf('%s|%s\n', id, m); try, assert(false,'bad=%d',7); catch e, fprintf('%s\n', e.message); end;")
check S08 "$(printf 'warning: val=5\nW:x|val=5\nbad=7')" "$out"
out=$(ev 'disp("abc"); fprintf("fmt=%s\n", "xyz");')
check S09 "$(printf 'abc\nfmt=xyz')" "$out"
out=$(ev "x='ab'; switch x, case 'ac', r=1; otherwise, r=0; end; fprintf('r=%d\n', r);")
check S10a "r=0" "$out"
out=$(ev "x='beta'; try, switch x, case {'alpha','beta'}, r=1; otherwise, r=0; end; fprintf('r=%d\n', r); catch e, fprintf('ERR %s\n', e.message); end;")
check S10b "r=1" "$out"
out=$(ev "m=quantile([1 2;3 4],0.5); fprintf('n=%d v=%g\n', numel(m), m(1));")
check S11 "n=2 v=2" "$out"
out=$(ev "fprintf('cdf=%g,%g inv=%g,%g\n', normcdf(-inf), normcdf(inf), norminv(0), norminv(1));")
check S12a "cdf=0,1 inv=-Inf,Inf" "$out"
out=$(ev "fprintf('%.12f %.12f\n', normcdf(1), norminv(0.975));")
check S12b "0.841344746069 1.959963984540" "$out"
out=$(ev "u=unique([3 1 3 2],'stable'); fprintf('%d,%d,%d\n', u(1),u(2),u(3));")
check S13 "3,1,2" "$out"
out=$(ev "[q,r]=deconv([1 3 5 4],[1 2]); fprintf('qn=%d rn=%d res=%g\n', numel(q), numel(r), norm(conv(q,[1 2])+r-[1 3 5 4]));")
check S14 "qn=3 rn=4 res=0" "$out"
out=$(ev "y=filtfilt([0.5 0.5],1,ones(1,10)); fprintf('%g %g %g\n', y(1), y(9), y(10));")
check S15 "1 1 1" "$out"
out=$(ev "fprintf('extra=%g near=%g spline=%g\n', interp1([0 1],[0 1],2), interp1([0 1 2],[10 20 30],1.4,'nearest'), interp1([0 1 2 3],[0 1 4 9],1.5,'spline'));")
check S16 "extra=NaN near=20 spline=2.25" "$out"
out=$(ev "h=rgb2hsv(uint8(reshape([255 0 0],1,1,3))); fprintf('%g %g %g\n', h(1),h(2),h(3));")
check S17 "0 1 1" "$out"
out=$(ev "fprintf('%g %g\n', immse(uint8([1 2]),uint8([1 3])), immse(uint8([1 3]),uint8([1 2])));")
check S18 "0.5 0.5" "$out"
out=$(ev "fprintf('d=%.4f u8=%.4f\n', psnr([1 2],[1 3]), psnr(uint8([0 10]),uint8([0 9])));")
check S19 "d=3.0103 u8=51.1411" "$out"
out=$(ev "G=uint8([0 64;128 255]); imwrite(G,'$tmp/v_g.png'); G2=imread('$tmp/v_g.png'); fprintf('%s %g\n', class(G2), G2(2,2));")
check S20 "uint8 255" "$out"
out=$(ev "fprintf('%g %g\n', gammainc(Inf,1), gammainc(Inf,0.5));")
check S35 "1 1" "$out"
out=$(ev "try, reallog(-1); fprintf('NOERR\n'); catch e, fprintf('ERR\n'); end; try, realsqrt(-1); fprintf('NOERR\n'); catch e, fprintf('ERR\n'); end;")
check S36 "$(printf 'ERR\nERR')" "$out"
out=$(ev "d=detrend([10 20 30 50]); fprintf('%dx%d\n', size(d,1), size(d,2));")
check S38 "1x4" "$out"
out=$(ev "h=rgb2hsv([1 0 0]); fprintf('%g %g %g\n', h(1),h(2),h(3));")
check S39 "0 1 1" "$out"
out=$(ev "fprintf('%s|%s\n', string(true), string(1+2i));")
check S40 "true|1+2i" "$out"

echo "r4_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
