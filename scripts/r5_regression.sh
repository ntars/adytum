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
check_has() { # check_has <id> <substring> <actual>
  local id="$1" pat="$2" got="$3"
  if [[ "$got" == *"$pat"* ]]; then
    pass=$((pass + 1))
  else
    echo "FAIL $id: expected substring [$pat] in [$got]" >&2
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
out=$(ev "c=compose('%.2f',[1.234 5.678]); fprintf('%s|%s|%s|%d ',class(c),c(1),c(2),numel(c)); d=compose('%d-%d',3,4); fprintf('%s|%s\n',class(d),d);")
check S17 "string|1.23|5.68|2 string|3-4" "$out"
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

# ---------------- E wave 1: language/OOP/handles/containers ----------------
cat > "$tmp/e01.m" <<'M'
classdef (Sealed) R5SY
  properties x = 1
  end
end
s = R5SY();
fprintf('%g ', s.x);
classdef (Sealed) R5SEALED
  properties x = 1
  end
end
classdef R5SEALEDSUB < R5SEALED
end
caught = 0;
try
  q = R5SEALEDSUB();
catch
  caught = 1;
end
fprintf('%d\n', caught);
M
out=$(runfile "$tmp/e01.m")
check E01 "1 1" "$out"
cat > "$tmp/e02.m" <<'M'
classdef R5H < handle
  properties v = 1
  end
end
a = R5H();
b = a;
fprintf('%d ', a == b);
f = @sin;
g = @sin;
fprintf('%d ', f == g);
fig = figure('Visible', 'off');
plot(1:2);
subplot(2,2,1); plot(1:2); a1 = gca();
subplot(2,2,2); plot(2:3); a2 = gca();
fprintf('%d %d %d\n', a1 ~= a2, a1 == a2, gca() == gca());
close(fig);
M
out=$(runfile "$tmp/e02.m")
check E02 "1 1 1 0 1" "$out"
out=$(ev "r=cellfun(@(x) error('X:y','bad'),{1,2},'ErrorHandler',@(e,x) -1); fprintf('%d %d\n',r(1),r(2));")
check E03 "-1 -1" "$out"
out=$(ev "fprintf('%d ',exist('functions')); f=functions(@sin); fprintf('%s %s %s\n',class(f),f.function,f.type);")
check E04 "5 struct sin simple" "$out"
cat > "$tmp/mfname.m" <<'M'
fprintf('[%s]\n', mfilename());
M
out=$(runfile "$tmp/mfname.m")
check E05 "[mfname]" "$out"
out=$(ev "r=regexprep({'a1','b2'},'\d','#'); fprintf('%s %s %s ',class(r),r{1},r{2}); s=strtrim({' a ',' b '}); fprintf('%s %s %s ',class(s),s{1},s{2}); c=contains({'abc','xyz'},'y'); fprintf('%d%d ',c(1),c(2)); p=replace({'ab','cb'},'b','X'); fprintf('%s %s ',p{1},p{2}); j=strjoin([\"a\" \"b\"],'-'); fprintf('%s %s ',class(j),j); z=str2double({'1','2'}); fprintf('%s %g %g\n',class(z),z(1),z(2));")
check E06 "cell a# b# cell a b 01 aX cX string a-b double 1 2" "$out"
out=$(ev "c=strsplit('a,b;c',{',',';'}); c2=strsplit('a1b2c','\d','DelimiterType','regularexpression'); fprintf('%d %d %s\n',numel(c),numel(c2),c2{2});")
check E07 "3 3 b" "$out"
out=$(ev "A=[1 2;3 4;5 6]; [Q,R,p]=qr(A,'vector'); fprintf('%s %d %d ok=%d\n',class(p),numel(p),size(p,1),norm(A(:,p)-Q*R)<1e-9);")
check E08 "double 2 2 ok=1" "$out"
out=$(ev "r=accumarray([1;1;2],[3;4;5],[3 1],@max); r2=accumarray([1 1;2 2],[1;2],[2 2]); fprintf('%g,%g,%g %g,%g,%g,%g\n',r(1),r(2),r(3),r2(1,1),r2(2,1),r2(1,2),r2(2,2));")
check E09 "4,5,0 1,0,0,2" "$out"
cat > "$tmp/e34.m" <<'M'
classdef R5Abs
  methods (Abstract)
    area(obj)
  end
end
caught = 0;
try
  a = R5Abs();
catch
  caught = 1;
end
fprintf('%d\n', caught);
M
out=$(runfile "$tmp/e34.m")
check E34 "1" "$out"

# ---------------- E wave 2: datetime/categorical/timetable/table ----------------
out=$(ev "u=unique(datetime({'2020-01-02';'2020-01-01';'2020-01-02'})); fprintf('%d %d %d\n',numel(u),u(1).Day,u(2).Day);")
check E10 "2 1 2" "$out"
out=$(ev "d=datetime({'2020-01-01';'2020-01-02'}); t=d'; fprintf('%s %dx%d %d\n',class(t),size(t,1),size(t,2),t(2).Day);")
check E11 "datetime 1x2 2" "$out"
out=$(ev "d=duration(1,2,3); s=string(d); fprintf('%s|%s\n',class(s),s);")
check E12 "string|01:02:03" "$out"
out=$(ev "c=categorical({'a','b'}); x=char(c(1)); fprintf('%s [%s]\n',class(x),x);")
check E13 "char [a]" "$out"
out=$(ev "c=categorical({'low','high'},'Ordinal',true); fprintf('%d %d %d\n',isordinal(c),c(1)<c(2),c(2)>c(1));")
check E14 "1 1 1" "$out"
out=$(ev "c=categorical({'a','b'}); c(1)='b'; fprintf('%s %s\n',char(c(1)),char(c(2)));")
check E15 "b b" "$out"
out=$(ev "T=table([1;1;2;2],{'a';'b';'a';'b'},[10;20;30;40],'VariableNames',{'ID','Name','Val'}); U=unstack(T,'Val','Name'); fprintf('w=%d vars=%s v=%g,%g\n',width(U),strjoin(U.Properties.VariableNames,','),U.a(2),U.b(2));")
check E16 "w=3 vars=ID,a,b v=30,40" "$out"
out=$(ev "T=timetable([1 2 3],[10;20;30]); R=retime(T,[1.4 2.6],'nearest'); fprintf('%d %g %g\n',numel(R.Time),R.Data(1),R.Data(2));")
check E17 "2 10 30" "$out"
out=$(ev "t1=datetime({'2020-01-01';'2020-01-02'}); TT1=timetable(t1,[1;2],'VariableNames',{'A'}); t2=datetime({'2020-01-02';'2020-01-03'}); TT2=timetable(t2,[20;30],'VariableNames',{'B'}); J=synchronize(TT1,TT2); fprintf('%d %d %d %g %g %d\n',numel(J.Time),J.Time(1).Day,J.Time(2).Day,J.A(2),J.B(2),isnan(J.A(3)));")
check E18 "3 1 2 2 20 1" "$out"
out=$(ev "TT=timetable(datetime(2020,1,1),5); fprintf('%s %d\n',class(TT),isfield(TT.Properties,'VariableNames'));")
check E19 "timetable 1" "$out"
out=$(ev "[G,ID]=findgroups({'b';'a';'b'}); fprintf('%d %d %d %d %s %s\n',numel(G),G(1),G(2),G(3),ID{1},ID{2});")
check E20 "3 2 1 2 a b" "$out"

# ---------------- E wave 3: IO/JSON/graphics/numeric APIs ----------------
printf 'x,y\n1,2\n3\n' > "$tmp/ragged.csv"
out=$(ev "T=readtable('$tmp/ragged.csv'); fprintf('%dx%d %g %d\n',height(T),width(T),T.x(2),isnan(T.y(2)));")
check E21 "2x2 3 1" "$out"
out=$(ev "s=jsonencode(struct('a',1,'b',2),'PrettyPrint',true); fprintf('%d %s\n',any(s==char(10)),class(s));")
check E22 "1 char" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); axis equal; axis off; axis on; axis square; axis tight; axis('equal'); fprintf('ok\n'); close(f);")
check E23 "ok" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); ax=gca(); xl=xlim(ax); xlim(ax,[0 4]); axis(ax,[0 4 0 4]); fprintf('%d %d %d\n',numel(xl),isequal(xlim(),[0 4]),isequal(ylim(),[0 4])); close(f);")
check E24 "2 1 1" "$out"
out=$(ev "f=figure('Visible','off'); h=plot(1:3); set(h,'Color',[1 0 0],'LineWidth',2); c=get(h,'Color'); fprintf('%g %.1f %.1f %s %s\n',get(h,'LineWidth'),c(1),c(2),get(h,'Marker'),get(h,'LineStyle')); close(f);")
check E25 "2 1.0 0.0 none -" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); set(gca,'FontSize',14); fprintf('%g\n',get(gca,'FontSize')); close(f);")
check E26 "14" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); colormap('jet'); c=colormap(); fprintf('%dx%d %.2f %.2f\n',size(c,1),size(c,2),c(1,1),c(end,1)); close(f);")
check E27 "64x3 0.00 0.50" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); fprintf('%d %d ',exist('jet'),exist('parula')); c=jet(64); fprintf('%dx%d %.2f ',size(c,1),size(c,2),c(1,1)); colormap('cool'); cm=colormap(); fprintf('%d %.2f %.2f\n',size(cm,2),cm(1,1),cm(1,2)); close(f);")
check E28 "2 2 64x3 0.00 3 0.00 1.00" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); colormap([1 0 0;0 1 0]); cm=colormap(); fprintf('%dx%d %.1f %.1f %.1f\n',size(cm,1),size(cm,2),cm(1,1),cm(1,2),cm(2,2)); close(f);")
check E29 "2x3 1.0 0.0 1.0" "$out"
out=$(ev "[n,e,b]=histcounts([1 2 2 3],[1 2 3]); fprintf('%d %d | %g %g | %d %d %d %d\n',n(1),n(2),e(1),e(3),b(1),b(2),b(3),b(4));")
check E30 "1 3 | 1 3 | 1 2 2 2" "$out"
out=$(ev "fprintf('%.4f %.4f\n',corr([1;2;3],[1;3;2],'Type','Spearman'),corr([1;2;3],[1;2;4],'Type','Spearman'));")
check E31 "0.5000 1.0000" "$out"
out=$(ev "[p,S,mu]=polyfit([1 2 3],[2 4 6],1); fprintf('%.4f %.4f | %.4f %.4f\n',S.normr,p(1),mu(1),mu(2));")
check E32 "0.0000 2.0000 | 2.0000 1.0000" "$out"
out=$(ev "opts=optimset('TolX',1e-10); x=fminbnd(@(x)cos(x),0,3,opts); y=fminbnd(@(x)cos(x),0,4,opts); fprintf('%.6f %.6f\n',x,y);")
check E33 "3.000000 3.141593" "$out"

# ---------------- D wave: display/diagnostics ----------------
out=$(ev "d=datetime(2020,1,15); fprintf('[%s]\n',char(d));")
check D01 "[15-Jan-2020 00:00:00]" "$out"
out=$(ev "fprintf('%g|%.4g|%.10g\n',1e-5,10000,1e-10);")
check D02 "1e-05|1e+04|1e-10" "$out"
cat > "$tmp/short_err.m" <<'M'
function short_err()
  x = 1;
  inner();
end
function inner()
  % helper
  error('MyMod:Fail', 'oops %d', 42);
end
M
out=$(runfile "$tmp/short_err.m")
check_has D03a "short_err.m:7:" "$out"
out=$("$bin" --trace-errors run "$tmp/short_err.m" 2>&1)
check_has D03b "inner (short_err.m:7:" "$out"
check_has D03c "short_err.m:3:3" "$out"
if [[ "$out" == *"short_err.m:1:1"* ]]; then check D03d "no-spurious" "spurious"; else check D03d "no-spurious" "no-spurious"; fi
cat > "$tmp/d04.m" <<'M'
try
  helper2(5);
catch e
  rp = getReport(e);
  fprintf('%d %s %d|%d %d %d\n', e.stack(1).line > 1, e.stack(1).name, numel(e.stack), contains(rp, 'helper2'), contains(rp, 'boom 5'), contains(rp, 'Error in'));
end
function helper2(x)
  z = x + 1;
  error('X:deep', 'boom %d', x);
end
M
out=$(runfile "$tmp/d04.m")
check D04 "1 helper2 2" "${out%%|*}"
check D05 "1 1 1" "${out#*|}"
out=$(ev "try, error('plain message'); catch e, fprintf('[%s]\n', e.identifier); end")
check D06 "[]" "$out"
out=$(ev "f=figure('Visible','off'); h=plot(1:3); ax=gca(); cb=colorbar(); fprintf('%s %s %s %d %d\n',class(h),class(ax),class(cb),isgraphics(h),ishandle(h)); close(f);")
check D07 "Line Axes ColorBar 1 1" "$out"

echo "r5_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
