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

# ---------------- S wave: linalg/math ----------------
out=$(ev "A=[1 0;0 2;0 0]; [U,S,V]=svd(A); fprintf('%dx%d %dx%d %dx%d r=%d ',size(U,1),size(U,2),size(S,1),size(S,2),size(V,1),size(V,2),norm(U*S*V'-A)<1e-9); [U2,S2,V2]=svd(A,'econ'); fprintf('%dx%d %dx%d r=%d\n',size(U2,1),size(U2,2),size(S2,1),size(S2,2),norm(U2*S2*V2'-A)<1e-9);")
check S22 "3x3 3x2 2x2 r=1 3x2 2x2 r=1" "$out"
out=$(ev "A=[1 0;0 2;0 0]; [U,S,V]=svd(A,0); fprintf('%dx%d %dx%d\n',size(S,1),size(S,2),size(U,1),size(U,2));")
check S22b "2x2 3x2" "$out"
out=$(ev "[U,T]=schur([0 1;-1 0]); fprintf('real=%d,%d r=%d\n',isreal(U),isreal(T),norm(U*T*U'-[0 1;-1 0])<1e-9);")
check S23 "real=1,1 r=1" "$out"
out=$(ev "X=sylvester([1 2;0 3],[4 0;0 5],eye(2)); fprintf('r=%d\n',norm([1 2;0 3]*X+X*[4 0;0 5]-eye(2))<1e-9);")
check S24 "r=1" "$out"
out=$(ev "K=kron([1 2;3 4],eye(2)); fprintf('%.0f %.0f %.0f ',K(1,3),K(3,1),K(4,4)); K2=kron([1 1i],[2 3]); fprintf('%dx%d %g %g %gi %gi\n',size(K2,1),size(K2,2),real(K2(1)),real(K2(2)),imag(K2(3)),imag(K2(4)));")
check S25 "2 3 4 1x4 2 3 2i 3i" "$out"
out=$(ev "A=reshape(1:24,2,3,4); C=cat(2,A,2*A); A3=reshape(1:6,1,2,3); F=cat(2,A3); fprintf('%dx%dx%d %dx%dx%d n=%d\n',size(C,1),size(C,2),size(C,3),size(F,1),size(F,2),size(F,3),numel(F));")
check S26 "2x6x4 1x2x3 n=6" "$out"
out=$(ev "fprintf('%.4f %.4f %.4f\n',gammaln(10),gammaln(100),gammaln(1000));")
check S27 "12.8018 359.1342 5905.2204" "$out"
out=$(ev "fprintf('%.6f %.6f %.6f\n',expint(1),expint(2),expint(3));")
check S28 "0.219384 0.048901 0.013048" "$out"
out=$(ev "fprintf('factorial(170)=%g factorial(171)=%g\n',factorial(170),factorial(171));")
check S29 "factorial(170)=7.25742e+306 factorial(171)=Inf" "$out"
out=$(ev "C=nchoosek([1 2 3 4],2); fprintf('%dx%d sum=%.0f %.0f,%.0f,%.0f\n',size(C,1),size(C,2),sum(C(:)),C(1,1),C(1,2),C(6,2));")
check S30 "6x2 sum=30 1,2,4" "$out"
out=$(ev "q=quantile([1 2 3 4 5],[0.25 0.5 0.75]); fprintf('%.4f %.4f %.4f q25=%.4f iqr=%.4f\n',q,quantile([1 2 3 4],0.25),iqr([1 2 3 4 5]));")
check S31 "1.7500 3.0000 4.2500 q25=1.5000 iqr=2.5000" "$out"

# ---------------- S wave: tables/io/json ----------------
out=$(ev "T=table([1;2;3],{'a';'b';'c'},'VariableNames',{'ID','Name'}); fprintf('%g\n',T{2,'ID'});")
check S32 "2" "$out"
out=$(ev "T=table([1;1;2],[10;20;30],'VariableNames',{'G','V'}); S=groupsummary(T,'G','mean','V'); fprintf('w=%d vars=%s\n',width(S),strjoin(S.Properties.VariableNames,','));")
check S33 "w=3 vars=G,GroupCount,mean_V" "$out"
out=$(ev "T=table({1,2;3,4},'VariableNames',{'M'}); U=splitvars(T,'M'); fprintf('w=%d vars=%s\n',width(U),strjoin(U.Properties.VariableNames,','));")
check S34 "w=2 vars=M_1,M_2" "$out"
out=$(ev "T=timetable([1 2 3],[10;20;30]); fprintf('h=%d w=%d numelTime=%d\n',height(T),width(T),numel(T.Time));")
check S35 "h=3 w=1 numelTime=3" "$out"
out=$(ev "c=categorical({'b','a','b'}); d=double(c); fprintf('%d,%d,%d\n',d(1),d(2),d(3));")
check S36 "2,1,2" "$out"
printf 'name,val\nalice,1\nbob,2\n' > "$tmp/quotes.csv"
out=$(ev "T=readtable('$tmp/quotes.csv','TextType','string'); fprintf('%s %s\n',class(T.name),T.name(1));")
check S37 "string alice" "$out"
printf '\357\273\277label,val\nx,1\ny,2\n' > "$tmp/bom.csv"
out=$(ev "T=readtable('$tmp/bom.csv'); fprintf('%s,%s\n',T.Properties.VariableNames{1},T.Properties.VariableNames{2});")
check S38 "label,val" "$out"
out=$(ev "T=table([5;6],{'u';'v'},'VariableNames',{'A','B'}); writetable(T,'$tmp/rw.xlsx'); R=readmatrix('$tmp/rw.xlsx'); fprintf('%dx%d %g\n',size(R,1),size(R,2),R(2,1));")
check S39 "2x1 6" "$out"
out=$(ev "T=table([1;2],{'x';'y'},'VariableNames',{'ID','TXT'}); writetable(T,'$tmp/wt.tsv','Delimiter','\t'); fid=fopen('$tmp/wt.tsv','r'); b=fread(fid,3,'uint8'); fclose(fid); fprintf('%d,%d,%d\n',b(1),b(2),b(3));")
check S40a "73,68,9" "$out"
printf 'A\tB\n1\t2\n' > "$tmp/tab.tsv"
out=$(ev "T2=readtable('$tmp/tab.tsv','Delimiter','\t'); fprintf('%d %s\n',width(T2),strjoin(T2.Properties.VariableNames,','));")
check S40b "2 A,B" "$out"
out=$(ev "J=jsondecode('[{\"a\":1},{\"a\":2}]'); fprintf('%s %d %g %g\n',class(J),numel(J),J(1).a,J(2).a);")
check S41 "struct 2 1 2" "$out"

# ---------------- S wave: image/graphics ----------------
out=$(ev "G=uint8([0 64;128 255]); imwrite(G,'$tmp/s42.jpg'); fid=fopen('$tmp/s42.jpg','r'); b=fread(fid,2,'uint8'); fclose(fid); J=imread('$tmp/s42.jpg'); ji=imfinfo('$tmp/s42.jpg'); fprintf('%d,%d %s %s\n',b(1),b(2),class(J),ji.Format);")
check S42 "255,216 uint8 jpg" "$out"
out=$(ev "A=uint8(reshape(mod(1:3*40*50,256),40,50,3)); Rs=imresize(A,0.5); fprintf('%s %dx%dx%d\n',class(Rs),size(Rs,1),size(Rs,2),size(Rs,3));")
check S44 "uint8 20x25x3" "$out"
out=$(ev "A=uint8(reshape(mod(1:3*40*50,256),40,50,3)); C=imcrop(A,[10 10 19 19]); fprintf('%dx%dx%d\n',size(C,1),size(C,2),size(C,3));")
check S45 "19x19x3" "$out"
out=$(ev "f=figure('Visible','off'); vals={bar([1 2 3]),barh([1 2]),scatter([1 2],[2 4]),pie([1 2]),surf(peaks(4)),mesh(peaks(4)),contour(peaks(4)),contourf(peaks(4)),imagesc(magic(4)),pcolor(magic(4)),histogram([1 2 2 3]),histfit([1 2 3 4 5]),boxplot([1 2 3 4]),heatmap([1 2;3 4]),plot3([1 2],[1 2],[1 2]),fill([0 1 1],[0 0 1],'r'),patch([0 1 1],[0 0 1],'g'),bar3(magic(3)),histogram2([1 2 2],[1 1 2])}; n=0; for k=1:numel(vals); if numel(vals{k})>=1; n=n+1; end; end; fprintf('%d\n',n); close(f);")
check S46 "19" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); tv=get(gca,'XTick'); fprintf('%d\n',numel(tv)>0); close(f);")
check S47 "1" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); cb=colorbar(); fprintf('%d\n',numel(cb)); close(f);")
check S48 "1" "$out"

# ---------------- S wave: classdef property validation (S01) ----------------
cat > "$tmp/s01.m" <<'M'
classdef R5P
  properties
    x (1,1) double {mustBePositive} = 5
  end
end
p = R5P();
fprintf('%g ', p.x);
caught = 0;
try
  p.x = -2;
catch
  caught = 1;
end
fprintf('%d\n', caught);
M
out=$(runfile "$tmp/s01.m")
check S01 "5 1" "$out"

echo "r5_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
