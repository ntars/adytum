#!/usr/bin/env bash
# R6 blind-test regression assertions (83 defects: P/S/E/D waves).
# Usage: bash scripts/r6_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r6_regression: no adytum binary" >&2; exit 2; }
bin_abs="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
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
check_not_has() { # check_not_has <id> <substring> <actual>
  local id="$1" pat="$2" got="$3"
  if [[ "$got" != *"$pat"* ]]; then
    pass=$((pass + 1))
  else
    echo "FAIL $id: unexpected substring [$pat] in [$got]" >&2
    fails=$((fails + 1))
  fi
}
ev() { "$bin_abs" eval "$1" 2>&1; }
runfile() { "$bin_abs" run "$1" 2>&1; }

# ---------------- P wave ----------------
out=$(ev "g=gcd([12 18 24],6); l=lcm([4 6 8],2); g2=gcd([12 18;20 30],6); fprintf('%d %d %d %d %d\n',g(1),g(3),l(2),g2(1,2),g2(2,1));")
check P01 "6 6 6 6 2" "$out"

# ---------------- S wave: strings/format/IO/errors ----------------
out=$(ev "c=categorical({'a','b';'b','a'}); fprintf('%dx%d\n',size(c,1),size(c,2));")
check S01 "2x2" "$out"
out=$(ev "try; cat(1,[1 2],[1 2 3]); fprintf('OK\n'); catch e; fprintf('ERR %s\n',e.identifier); end; try; cat(2,[1;2],[1;2;3]); fprintf('OK\n'); catch e; fprintf('ERR %s\n',e.identifier); end;")
check S02 "$(printf 'ERR Adytum:DimensionsMismatch\nERR Adytum:DimensionsMismatch')" "$out"
out=$(ev "[a,b]=cellfun(@(x) deal(x,x*2),{1,2}); [a2,b2]=arrayfun(@(x) deal(x,x*2),1:3); s=arrayfun(@(x) struct('v',x),1:2); fprintf('%d %d %d %d %s %d\n',numel(a),numel(b),numel(a2),numel(b2),class(s),numel(s));")
check S03 "2 2 3 3 struct 2" "$out"
out=$(ev "u=upper(['ab';'cd']); l=lower(['AB';'CD']); fprintf('%dx%d|%dx%d|%s\n',size(u,1),size(u,2),size(l,1),size(l,2),u(1,:));")
check S04 "2x2|2x2|AB" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); clf; n=numel(get(gca,'Children')); close(f); fprintf('%d\n',n);")
check S05 "0" "$out"
# S06: MATLAB public semantics: char + double concatenates as char (report probe expected double; documented diff)
out=$(ev "x=[1 'a']; fprintf('%s %d %d\n',class(x),double(x(1)),double(x(2)));")
check S06 "char 1 97" "$out"
out=$(ev "d=datetime(2020,1,15,13,30,0); e=datetime(2020,1,15,0,0,0); fprintf('%s|%s\n',datestr(d,'HH:MM PM'),datestr(e,'HH:MM PM'));")
check S07 "01:30 PM|12:00 AM" "$out"
out=$(ev "a=dec2bin(10,6); b=dec2hex(10,4); c=dec2bin([1 2 3]); fprintf('%s|%s|%dx%d\n',a,b,size(c,1),size(c,2));")
check S08 "001010|000A|3x2" "$out"
out=$(ev "dlmwrite('$tmp/s09.txt',[1 2],'delimiter',';'); s=fileread('$tmp/s09.txt'); fprintf('%d %d\n',numel(s),contains(s,'delimiter'));")
check S09 "4 0" "$out"
out=$(ev "fprintf('%d %d %d %d\n',numel(sum(zeros(0,3))),numel(mean(zeros(0,3))),numel(prod(zeros(0,3))),numel(any(zeros(0,3))));")
check S10 "3 3 3 3" "$out"
out=$(ev "try; error(struct('identifier','X:s','message','mm')); catch e; fprintf('[%s]|[%s]\n',e.identifier,e.message); end")
check S11 "[X:s]|[mm]" "$out"
printf '1 2\n3 4\n' > "$tmp/s12.txt"
out=$(ev "fid=fopen('$tmp/s12.txt','r'); A=fscanf(fid,'%d'); fclose(fid); fid=fopen('$tmp/s12.txt','r'); B=fscanf(fid,'%d',[2 2]); fclose(fid); fprintf('%dx%d %d | %.0f %.0f %.0f %.0f\n',size(A,1),size(A,2),numel(A),B(1,1),B(2,1),B(1,2),B(2,2));")
check S12 "4x1 4 | 1 2 3 4" "$out"
out=$(ev "fid=fopen('$tmp/s13.bin','w'); n=fwrite(fid,uint8([1 2 3]),'uint8'); fclose(fid); d=dir('$tmp/s13.bin'); fprintf('%d %d\n',n,d.bytes);")
check S13 "3 3" "$out"
out=$(ev "g=gamma(-1); fprintf('%d\n',isinf(g)||isnan(g));")
check S14 "1" "$out"
out=$(ev "fprintf('%.6f\n',gammaincinv(0.5,2));")
check S15 "1.678347" "$out"
out=$(ev "fprintf('%d\n',isinf(gammaln(Inf)));")
check S16 "1" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); hold on; plot(4:6); n=numel(get(gca,'Children')); hold off; close(f); fprintf('%d\n',n);")
check S17 "2" "$out"
out=$(ev "A=uint8([1 2;3 4]); B=imrotate(A,90); fprintf('%s\n',class(B));")
check S18 "uint8" "$out"
cat > "$tmp/inp.m" <<'M'
x = input('Enter: ');
fprintf('got=%g\n', x);
M
out=$(printf '42\n' | "$bin_abs" run "$tmp/inp.m" 2>&1)
check_has S19a "got=42" "$out"
out=$(printf '3.5\n' | "$bin_abs" run "$tmp/inp.m" 2>&1)
check_has S19b "got=3.5" "$out"
out=$(ev "j=jsondecode('[true,false]'); fprintf('%s %d\n',class(j),numel(j));")
check S20 "logical 2" "$out"
out=$(ev "fprintf('%.4f\n',kurtosis([1 2 3 4]));")
check S21 "-1.3600" "$out"
out=$(ev "p=legendre(2,0.5); fprintf('%dx%d %.4f\n',size(p,1),size(p,2),p(1));")
check S22 "1x3 -0.1250" "$out"
out=$(ev "a=mat2str([1/3 2],4); b=mat2str(int8([1 2]),'class'); fprintf('%s|%s\n',a,b);")
check S23 "[0.3333 2]|int8([1 2])" "$out"
cat > "$tmp/mf_inner.m" <<'M'
function r = mf_inner()
r = mfilename();
end
M
cat > "$tmp/mf_caller.m" <<'M'
r = mf_inner();
fprintf('%s\n', r);
M
out=$(cd "$tmp" && "$bin_abs" run mf_caller.m 2>&1)
check S24 "mf_inner" "$out"
out=$(ev "s1=num2str([1 2;3 4]); s2=num2str([1;2;3]); fprintf('%d %d\n',size(s1,1),size(s2,1));")
check S25 "2 3" "$out"
out=$(ev "q=quantile([1 NaN 3 5],0.5); fprintf('%d\n',q==3 || isnan(q));")
check S26 "1" "$out"
out=$(ev "[t,m]=regexp('a1b2','(\d)','tokens','match'); fprintf('%s|%s|%s|%d\n',class(t),class(t{1}),class(m),numel(m));")
check S27 "cell|cell|cell|2" "$out"
out=$(ev "A=[0 1;-1 0]; [U,T]=schur(A,'complex'); fprintf('%d %d %d\n',isreal(T),isreal(U),norm(U*T*U'-A)<1e-9);")
check S28 "0 0 1" "$out"
out=$(ev "s=sprintf('%d',[]); t=sprintf('%d,',[]); fprintf('[%s][%s]\n',s,t);")
check S29 "[][]" "$out"
out=$(ev "fprintf('%s|%s|%s|%s\n',sprintf('%x',255),sprintf('%X',255),sprintf('%o',8),sprintf('%*.*f',8,2,3.14159));")
check S30 "ff|FF|10|    3.14" "$out"
out=$(ev "s=sprintf('%s',[\"a\",\"b\"]); fprintf('%d %s\n',strcmp(s,'ab'),s);")
check S31 "1 ab" "$out"
out=$(ev "s=string(missing); fprintf('%d %d\n',ismissing(s),strlength(s));")
check S32 "1 0" "$out"
# S33: MATLAB synchronize returns timetable on union of times (report script expected intersection; documented diff)
out=$(ev "t1=datetime({'2020-01-01';'2020-01-02'}); TT1=timetable(t1,[1;2],'VariableNames',{'A'}); t2=datetime({'2020-01-02';'2020-01-03'}); TT2=timetable(t2,[20;30],'VariableNames',{'B'}); J=synchronize(TT1,TT2); fprintf('%s %d %d %d %g %g %d\n',class(J),istimetable(J),height(J),width(J),J.A(2),J.B(2),isnan(J.A(3)));")
check S33 "timetable 1 3 2 2 20 1" "$out"
out=$(ev "c=categorical({'b','a','b'}); T=table(c,'VariableNames',{'C'}); fprintf('%dx%d\n',height(T),width(T));")
check S34 "3x1" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'N','S'}); v=T{2,2}; C=table2cell(T); s=table2struct(T); fprintf('%s|%s|%s\n',class(v),class(C{2,2}),class(s(2).S));")
check S35 "char|char|char" "$out"
out=$(ev "t=datetime({'2020-01-01';'2020-01-02'}); try; timetable(t,[1;2;3]); fprintf('OK\n'); catch e; fprintf('ERR %s\n',e.identifier); end")
check S36 "ERR Adytum:DimensionMismatch" "$out"
out=$(ev "fprintf('%.2f\n',trimmean([1 2 3 4 100],20));")
check S37 "3.00" "$out"
out=$(ev "T=table([1;2;3],'VariableNames',{'A'}); B=varfun(@mean,T); C=varfun(@mean,T,'OutputVariableNames',{'M'}); fprintf('%s|%s\n',strjoin(B.Properties.VariableNames,','),strjoin(C.Properties.VariableNames,','));")
check S38 "mean_A|M" "$out"

# ---------------- E wave: language/containers/datetime/table/plot/math ----------------
out=$(ev "f=figure('Visible','off'); plot(1:3); p=get(gca,'Position'); close(f); fprintf('%d\n',numel(p));")
check E01 "4" "$out"
out=$(ev "c=addcats(categorical({'a','b'}),'c','Before','a'); fprintf('OK %d %s\n',numel(categories(c)),categories(c){1});")
check E02 "OK 3 c" "$out"
out=$(ev "c=mergecats(categorical({'a','b'}),{'a','b'}); fprintf('OK %d\n',numel(categories(c)));")
check E03 "OK 1" "$out"
out=$(ev "c=categorical({'a','b'}); c(1)=missing; fprintf('OK %d\n',ismissing(c(1)));")
check E04 "OK 1" "$out"
out=$(ev "c=categorical([1 2 1]); fprintf('OK %d\n',numel(c));")
check E05 "OK 3" "$out"
out=$(ev "a=[{1},{2}]; b=[{1} {2}]; fprintf('OK %d %d\n',numel(a),numel(b));")
check E06 "OK 2 2" "$out"
out=$(ev "c1=strfind({'abc'},'b'); c2=strrep({'aa'},'a','z'); c3=count({'aaa'},'a'); fprintf('%d %d %d\n',numel(c1),strcmp(c2{1},'zz'),c3);")
check E07 "1 1 3" "$out"
cat > "$tmp/argfn.m" <<'M'
function argfn(varargin)
fprintf('n=%d', numel(varargin));
for k = 1:numel(varargin)
  fprintf(' [%s]', varargin{k});
end
fprintf('\n');
end
M
out=$("$bin_abs" run "$tmp/argfn.m" -- one two 2>&1)
check E08 "n=2 [one] [two]" "$out"
out=$(ev "d=datetime('2020-01-15T13:30:00'); e=datetime('2020-01-15T13:30:00Z'); fprintf('OK %d %d\n',hour(d),hour(e));")
check E09 "OK 13 13" "$out"
out=$(ev "d=datetime(2020,1,1,12,0,0,'TimeZone','UTC'); e=datetime(d,'TimeZone','America/New_York'); fprintf('OK %d\n',hour(e));")
check E10 "OK 7" "$out"
out=$(ev "f=figure('Visible','off'); h=plot(1:3); delete(h); a=ishandle(h); delete(f); b=ishandle(f); fprintf('%d %d\n',a,b);")
check E11 "0 0" "$out"
out=$(ev "d=duration(13,45,30); tod=timeofday(datetime(2020,1,15,13,30,0)); fprintf('OK %.0f %.0f %.0f %.0f\n',hour(d),minute(d),second(d),hour(tod));")
check E12 "OK 13 45 30 13" "$out"
out=$(ev "c=char(duration(1,2,3)); fprintf('OK %s\n',c);")
check E13 "OK 01:02:03" "$out"
out=$(ev "q=gammainc(1,2,'upper'); fprintf('OK %.6f\n',q);")
check E14 "OK 0.735759" "$out"
out=$(ev "T=table([1;1;2],'VariableNames',{'G'}); S=groupcounts(T,'G'); fprintf('OK %dx%d\n',height(S),width(S));")
check E15 "OK 2x3" "$out"
out=$(ev "A=uint8(reshape(mod(1:64*64,256),64,64)); imwrite(A,'$tmp/e16a.jpg','Quality',10); imwrite(A,'$tmp/e16b.jpg','Quality',95); a=strcmp(fileread('$tmp/e16a.jpg'),fileread('$tmp/e16b.jpg')); ok=0; try; imwrite(uint8(magic(4)),'$tmp/e16c.jpg','Quality',999); catch; ok=1; end; fprintf('%d %d\n',a,ok);")
check E16 "0 1" "$out"
out=$(ev "fprintf('%.4f\n',kurtosis([1 2 3 4],0));")
check E17 "-1.2000" "$out"
out=$(ev "p=legendre(2,0.5,'norm'); fprintf('OK %dx%d\n',size(p,1),size(p,2));")
check E18 "OK 1x3" "$out"
out=$(ev "A=[1 2;3 4]; [L,U,p]=lu(A,'vector'); fprintf('%d %dx%d\n',numel(p),size(p,1),size(p,2));")
check E19 "2 2x1" "$out"
out=$(ev "m=containers.Map('KeyType','double','ValueType','any'); m(3)='x'; fprintf('OK %d %s\n',m.Count,m(3));")
check E20 "OK 1 x" "$out"
cat > "$tmp/OpC.m" <<'M'
classdef OpC
  properties
    v
  end
  methods
    function o = OpC(v)
      o.v = v;
    end
    function r = plus(a, b)
      r = OpC(a.v + b.v);
    end
  end
end
M
cat > "$tmp/e21.m" <<'M'
o1 = OpC(2); o2 = OpC(3); o3 = o1 + o2;
fprintf('%s %g\n', class(o3), o3.v);
M
out=$(cd "$tmp" && "$bin_abs" run e21.m 2>&1)
check E21 "OpC 5" "$out"
out=$(ev "q=quantile([1 2;3 4],0.5,2); fprintf('OK %dx%d %.2f\n',size(q,1),size(q,2),q(2));")
check E22 "OK 2x1 3.50" "$out"
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'N','S'}); writetable(T,'$tmp/e23.xlsx'); U=readtable('$tmp/e23.xlsx'); fprintf('OK %dx%d\n',height(U),width(U));")
check E23 "OK 2x2" "$out"
out=$(ev "m1=regexp('abc','a(?=b)','match'); m2=regexp('aa','(a)\1','match'); m3=regexp('xab','(?<=x)a','match'); fprintf('OK %d %d %d\n',numel(m1),numel(m2),numel(m3));")
check E24 "OK 1 1 1" "$out"
out=$(ev "T=table([1;2],[3;4],'VariableNames',{'A','B'}); r=rowfun(@(a,b) a+b,T,'OutputVariableNames',{'S'}); fprintf('OK %.0f %d\n',r.S(1),height(r));")
check E25 "OK 4 2" "$out"
out=$(ev "y=smoothdata([1 2 3 4],'movmean',3); fprintf('OK %.2f\n',y(2));")
check E26 "OK 2.00" "$out"
out=$(ev "T=table([1;2],[\"b\";\"a\"],'VariableNames',{'N','S'}); U=sortrows(T,'S'); fprintf('OK %.0f\n',U.N(1));")
check E27 "OK 2" "$out"
out=$(ev "d=det(sparse([1 2;2 4])); fprintf('OK %g\n',d);")
check E28 "OK 0" "$out"
out=$(ev "pp=spline([1 2 3],[1 4 9]); y=ppval(pp,2.5); fprintf('OK %.4f\n',y);")
check E29 "OK 6.2500" "$out"
out=$(ev "try; error('X:c','m'); catch e; fprintf('%d\n',isfield(e.stack(1),'column')); end")
check E30 "1" "$out"
out=$(ev "s=string(categorical({'a','b'})); fprintf('OK %d\n',numel(s));")
check E31 "OK 2" "$out"
out=$(ev "f=figure('Visible','off'); ax=subplot(1,2,1); n=numel(ax); h=ishandle(ax); close(f); fprintf('%d %d\n',n,h);")
check E32 "1 1" "$out"
out=$(ev "T1=table([1;2],'VariableNames',{'A'}); T2=table([3;4],'VariableNames',{'A'}); T=[T1;T2]; fprintf('OK %d\n',height(T));")
check E33 "OK 4" "$out"
out=$(ev "T=table([1;NaN;3],'VariableNames',{'N'}); U=fillmissing(T,'linear'); V=rmmissing(T); fprintf('%d %d %d\n',abs(U.N(2)-2)<1e-9,height(V),width(U));")
check E34 "1 2 1" "$out"
out=$(ev "f=figure('Visible','off'); tl=tiledlayout(1,2); ax=nexttile(); fprintf('%d %d %d %d\n',numel(tl),ishandle(tl),numel(ax),ishandle(ax)); close(f);")
check E35 "1 1 1 1" "$out"
out=$(ev "TT=timetable(datetime({'2020-01-01';'2020-01-02'}),[1;2]); fprintf('%s %d\n',strjoin(TT.Properties.VariableNames,','),TT.Var1(2));")
check E36 "Var1 2" "$out"
out=$(ev "f=figure('Visible','off'); h=title('Hi'); n=numel(h); ok=ishandle(h); close(f); fprintf('%d %d\n',n,ok);")
check E37 "1 1" "$out"
out=$(ev "f=figure('Visible','off'); plot(1:3); title('Hi'); t=get(gca,'Title'); s=t.String; fprintf('%s %s\n',class(t),s); close(f);")
check E38 "Text Hi" "$out"
out=$(ev "TT=timetable([3;1;2],[30;10;20]); S=sortrows(TT); fprintf('OK %.0f\n',S.Time(1));")
check E39 "OK 1" "$out"
out=$(ev "[n,s]=weekday(datetime(2020,1,5)); w=weekday(datetime(2020,1,5),'short'); fprintf('OK %d %s %s\n',n,s,w);")
check E40 "OK 1 Sun Sun" "$out"
out=$(ev "r=xcorr([1 2 3]); fprintf('OK %d\n',numel(r));")
check E41 "OK 5" "$out"

# ---------------- D wave: display/diagnostics ----------------
out=$("$bin_abs" doc zzzznosuch 2>&1); rc=$?
if [ "$rc" -ne 0 ]; then check D01 "nonzero" "nonzero"; else check D01 "nonzero" "rc=0:$out"; fi
out=$(ev "x=eval('1+2'); fprintf('x=%d\n',x);")
check D02a "x=3" "$out"
out=$(ev "o=evalc('x=eval(''1+2'');'); fprintf('%d\n',isempty(o));")
check D02b "1" "$out"
printf 'x=1;\ny=2;\nz=(3 + ;\n' > "$tmp/bad2.m"
out=$("$bin_abs" parse "$tmp/bad2.m" 2>&1)
check_has D03a "bad2.m:3:" "$out"
check_not_has D03b "bad2.m:17:" "$out"
out=$("$bin_abs" lint "$tmp/bad2.m" 2>&1)
check_has D03c "bad2.m:3:" "$out"

echo "r6_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
