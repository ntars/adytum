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
# R7 S19: MATLAB mod(x,0)=x, rem(x,0)=NaN (old expectation rem(5,0)=5 was the bug)
check S05 "5 NaN -5" "$out"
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

# ---------------- S wave part 2 ----------------
out=$(ev "A=1; B=2; w=whos(); fprintf('n=%d\n', numel(w));")
check S22a "n=2" "$out"
out=$(ev "A=1; save('$tmp/v_data.mat','A'); w=whos('-file','$tmp/v_data.mat'); fprintf('n=%d %s\n', numel(w), w(1).name);")
check S22b "n=1 A" "$out"
out=$(ev "h=hours(0:3); fprintf('%s:%d\n', class(h), numel(h));")
check S23a "duration:4" "$out"
out=$(ev "v=hours(1)+hours(0:3); fprintf('%s:%d %g %g\n', class(v), numel(v), v(1).Seconds, v(4).Seconds);")
check S23b "duration:4 3600 14400" "$out"
out=$(ev "c=caldays(0:3); d=datetime(2020,1,1)+caldays(0:3); fprintf('%s:%d dt=%d\n', class(c), numel(c), numel(d));")
check S24a "calendarDuration:4 dt=4" "$out"
out=$(ev "c=calmonths(1:3); fprintf('%s:%d\n', class(c), numel(c));")
check S24b "calendarDuration:3" "$out"
out=$(ev "c=categorical({'b','a','b'}); cats=categories(c); fprintf('n=%d cats=%s,%s\n', numel(c), cats{1}, cats{2});")
check S25a "n=3 cats=a,b" "$out"
out=$(ev "c=categorical({'a','b'}); x=c(2); fprintf('%s %d\n', class(x), numel(x));")
check S25b "categorical 1" "$out"
out=$(ev "c=categorical({'a','b'},{'b','a'}); fprintf('%s,%s\n', c.Categories{1}, c.Categories{2});")
check E24a "b,a" "$out"
out=$(ev "c=categorical({'a','b'},'Ordinal',true); fprintf('%d\n', c.Ordinal);")
check E24b "1" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); T2=addvars(T,[7;8],'NewName','Extra'); fprintf('%s\n', strjoin(T2.Properties.VariableNames,','));")
check S26a "ID,Name,Extra" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); T2=addvars(T,[7;8],'Extra','Before','ID'); fprintf('%s\n', strjoin(T2.Properties.VariableNames,','));")
check S26b "Extra,ID,Name" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); T2=addvars(T,[7;8],'Extra','After',1); fprintf('%s\n', strjoin(T2.Properties.VariableNames,','));")
check S26c "ID,Extra,Name" "$out"
out=$(ev "fid=fopen('$tmp/head.csv','w'); fprintf(fid,'A,B\n1,2\n3,4\n'); fclose(fid); M=readmatrix('$tmp/head.csv'); fprintf('%dx%d %g\n', size(M,1),size(M,2),M(1,1));")
check S27 "2x2 1" "$out"
out=$(ev "fid=fopen('$tmp/num.csv','w'); fprintf(fid,'1,2\n3,4\n5,6\n'); fclose(fid); M=readmatrix('$tmp/num.csv','NumHeaderLines',1); fprintf('nhl=%dx%d ', size(M,1),size(M,2)); M2=readmatrix('$tmp/num.csv','Range',[2 1 3 2]); fprintf('rng=%dx%d\n', size(M2,1),size(M2,2));")
check S28 "nhl=2x2 rng=2x2" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); fn='$tmp/book.xlsx'; writetable(T,fn); fid=fopen(fn,'r'); b=fread(fid,4,'uint8'); fclose(fid); fprintf('magic=%d,%d,%d,%d\n', b(1),b(2),b(3),b(4));")
check S29a "magic=80,75,3,4" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); fn='$tmp/book.xlsx'; writetable(T,fn); try, M=readmatrix(fn); fprintf('ok %dx%d\n', size(M,1), size(M,2)); catch e, fprintf('ERR %s\n', e.message); end;")
check S29b "ok 2x1" "$out"
out=$(ev "f=figure('Visible','off'); h=plot(1:3); lg=legend('a'); xl=xlim(); yl=ylim(); fprintf('h=%d lg=%d xl=%d yl=%d\n', numel(h),numel(lg),numel(xl),numel(yl)); close(f);")
check S30a "h=1 lg=1 xl=2 yl=2" "$out"
out=$(ev "f=figure('Visible','off'); plot([1 2 3],[4 5 6]); v=get(gca,'XLim'); fprintf('n=%d\n', numel(v)); close(f);")
check S30b "n=2" "$out"
cat > "$tmp/narg.m" <<'M'
fprintf('nargout_two=%d\n', nargout(@twofun));
function [a, b] = twofun(x)
  a = x; b = x + 1;
end
M
out=$(runfile "$tmp/narg.m")
check S31 "nargout_two=2" "$out"
out=$(ev "fprintf('%d %d %d %d\n', nargin(@sin), nargin('sin'), nargout('size'), nargout(@sin));")
check E03 "1 1 2 1" "$out"
out=$(ev "A=[1 2;3 4;5 6]; [Q,R]=qr(A,0); fprintf('%dx%d %dx%d\n', size(Q,1),size(Q,2),size(R,1),size(R,2));")
check S32a "3x2 2x2" "$out"
out=$(ev "A=[1 2;3 4;5 6]; [Q,R]=qr(A,'econ'); fprintf('%dx%d\n', size(Q,1),size(Q,2));")
check S32b "3x2" "$out"
out=$(ev "A=[4 2;2 3]; L=chol(A,'lower'); fprintf('same=%d ok=%d\n', isequal(L,chol(A)), norm(L*L'-A)<1e-12);")
check S33 "same=0 ok=1" "$out"
out=$(ev "A=[1 2;3 4;5 6]; [Q,R,P]=qr(A); fprintf('P=%dx%d ok=%d\n', size(P,1), size(P,2), norm(A*P-Q*R)<1e-10);")
check S34 "P=2x2 ok=1" "$out"

# ---------------- E wave part 1 ----------------
out=$(ev "x=1./[1 2]; fprintf('%g %g\n', x(1), x(2));")
check E01 "1 0.5" "$out"
out=$(ev "x=idivide(int32(7),int32(2),'floor'); y=idivide(int32(-7),int32(2),'fix'); fprintf('%s:%g %g\n', class(x), x, y);")
check E02 "int32:3 -3" "$out"
out=$(ev "f=@(x) @(y) x+y; g=f(3); fprintf('%d\n', g(4));")
check E04 "7" "$out"
out=$(ev "A=reshape(1:6,[],2); B=reshape(1:6,2,[]); fprintf('%dx%d %dx%d\n', size(A,1),size(A,2),size(B,1),size(B,2));")
check E05 "3x2 2x3" "$out"
out=$(ev "D=[1i 0;0 -1i]; d=diag(D); fprintf('%g %g\n', real(d(1)), imag(d(1)));")
check E06 "0 1" "$out"
out=$(ev "S=sparse([1 2],[2 3],[5 7],2,3); [i,j,v]=find(S); fprintf('%d %d %g\n', i(1), j(1), v(1));")
check E07 "1 2 5" "$out"
out=$(ev "[h,p,ci,st]=ttest([1 2 3 4 5],0); fprintf('%d %d %d\n', h, numel(ci), st.df);")
check E08 "1 2 4" "$out"
out=$(ev "[h,p,ci,st]=ttest2([1 2 3],[4 5 6]); fprintf('%d %d\n', h, st.df);")
check E08b "1 4" "$out"
out=$(ev "x=[1;2;3;4]; y=[3;5;7;9]; lm=fitlm(x,y); fprintf('%g %g %g\n', lm.Coefficients.Estimate(1), lm.Coefficients.Estimate(2), lm.Rsquared.Ordinary);")
check E09 "1 2 1" "$out"
out=$(ev "R=corrcoef([1 2 3],[2 4 6]); C=cov([1 2 3],[2 4 6]); fprintf('%g %g\n', R(1,2), C(1,2));")
check E10 "1 2" "$out"
out=$(ev "n=histcounts([1 2 2 3],[1 2 3]); p=histcounts([1 2 2 3],[1 2 3],'Normalization','probability'); fprintf('%d %d %g %g\n', n(1),n(2),p(1),p(2));")
check E11 "1 3 0.25 0.75" "$out"
out=$(ev "[lo,hi]=bounds([1 5 3]); [l2,h2]=bounds([1 5;3 2]); fprintf('%g %g %g %g\n', lo, hi, l2(1), h2(2));")
check E12 "1 5 1 5" "$out"
out=$(ev "c=conv([1 2 3],[1 1],'same'); v=conv([1 2 3],[1 1],'valid'); c2=conv2([1 2;3 4],eye(2),'same'); im=imfilter(ones(2),eye(3),'replicate'); fprintf('%g %g %g %g %g %dx%d %g\n', c(1),c(2),c(3),v(1),v(2),size(c2,1),size(c2,2),im(1,1));")
check E13 "3 5 3 3 5 2x2 3" "$out"
out=$(ev "[b,a]=butter(2,0.5,'high'); [b2,a2]=butter(2,[0.2 0.5]); fprintf('%d %d\n', abs(sum(b)/sum(a))<1e-9, abs(sum(b2)/sum(a2))<1e-9);")
check E14 "1 1" "$out"
out=$(ev "v=interp1([0 1],[0 1],2,'linear','extrap'); fprintf('%g\n', v);")
check E15 "2" "$out"
out=$(ev "[X,Y]=meshgrid(0:2,0:2); Z=2*X+3*Y+1; v=interp2(X,Y,Z,0.5,0.5); v2=interp2(X,Y,Z,0.5,0.5,'linear'); fprintf('%g %g\n', v, v2);")
check E16 "3.5 3.5" "$out"
out=$(ev "fprintf('%d %d %d %d %d %d\n', exist('atan2d'), exist('NaT'), exist('missing'), exist('head'), exist('tail'), exist('summary')); fprintf('%g %g\n', atan2d(1,1), isnan(missing()));")
check E18 "$(printf '2 2 2 2 2 2\n45 1')" "$out"
out=$(ev "A=cat(3,ones(2,2),ones(2,2)); fprintf('%dx%dx%d\n', size(A,1),size(A,2),size(A,3));")
check E25 "2x2x2" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'ID','Name'}); Ts=sortrows(T,'ID','descend'); fprintf('%d %d\n', Ts.ID(1), Ts.ID(2));")
check E30 "2 1" "$out"

# ---------------- E wave part 2 ----------------
out=$(ev "s=string(datetime(2020,1,1)); d=datetime(\"2020-01-01\"); fprintf('%s|%d\n', s, d.Day);")
check E19 "01-Jan-2020 00:00:00|1" "$out"
out=$(ev "d=datetime(2020,1,1:3); d2=[datetime(2020,1,1); datetime(2020,1,2)]; d3=repmat(datetime(2020,1,1),1,2); d4=datetime(2020,1,1):datetime(2020,1,3); d5=datetime(20200115,'ConvertFrom','yyyymmdd'); fprintf('%d %d %d %d %d\n', numel(d), size(d2,1), numel(d3), numel(d4), d5.Day);")
check E20 "3 2 2 3 15" "$out"
out=$(ev "TT=timetable(datetime(2020,1,1),1); t=datetime({'2020-01-01';'2020-01-02'}); TT2=timetable(t,[1;2],'VariableNames',{'X'}); fprintf('%d %d\n', istimetable(TT), numel(TT2.X));")
check E21 "1 2" "$out"
out=$(ev "d=dateshift(datetime(2020,1,15),'start','week'); d2=dateshift(datetime(2020,1,15),'end','week'); fprintf('%d %d\n', d.Day, d2.Day);")
check E22 "12 18" "$out"
out=$(ev "d=datetime('15/01/2020','InputFormat','dd/MM/yyyy'); d2=datetime('2020/01/15','InputFormat','yyyy/MM/dd'); fprintf('%d %d\n', d.Month, d2.Month);")
check E23 "1 1" "$out"
out=$(ev "d=datetime({'2020-01-01';'2020-01-02'})+caldays(1); d2=datetime({'2020-01-31';'2020-02-29'})+calmonths(1); fprintf('%d %d\n', numel(d), numel(d2));")
check E29 "2 2" "$out"

# ---------------- D wave ----------------
out=$(ev "disp(datetime(2020,1,15));")
check D01a "15-Jan-2020 00:00:00" "$out"
out=$(ev "disp(datetime({'2020-01-01';'2020-01-02'}));")
check D01b "$(printf '01-Jan-2020 00:00:00\n02-Jan-2020 00:00:00')" "$out"
out=$(ev "A=1; save('$tmp/v_data.mat','A'); ZZZZ=42; whos('-file','$tmp/v_data.mat');")
check D02 "$(printf '  Name      Size            Bytes  Class\n  A         1x1                  8  double')" "$out"
out=$(ev "[b,a]=butter(2,0.5); h=freqz(b,a); fprintf('n=%d\n', numel(h));")
check D03 "n=512" "$out"

echo "r4_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
