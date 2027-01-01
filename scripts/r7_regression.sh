#!/usr/bin/env bash
# R7 blind-test regression assertions (65 defects: S=35, E=25, D=5).
# Usage: bash scripts/r7_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r7_regression: no adytum binary" >&2; exit 2; }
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
ev() { "$bin_abs" eval "$1" 2>&1; }

# ---------------- S wave ----------------
# S01 kurtosis: biased (not excess) default, flag=0 correction, matrix dims/all
out=$(ev "fprintf('%.4f %.4f %s %s %.4f\n',kurtosis([1 2 3 4 5]),kurtosis([1 2 3 4 5],0),mat2str(size(kurtosis([1 2;3 4]))),mat2str(kurtosis([1 2;3 4],1,2)),kurtosis([1 2;3 4],1,'all'));")
check S01 "1.7000 1.8000 [1 2] [1;1] 1.6400" "$out"
# S02 skewness biased default and unbiased flag
out=$(ev "fprintf('%.6f %.6f\n',skewness([1 2 3 4 10]),skewness([1 2 3 4 10],0));")
check S02 "1.138420 1.697056" "$out"
# S03 gamma(Inf)
out=$(ev "fprintf('%d %d\n',isinf(gamma(Inf)),isinf(gamma(-2)));")
check S03 "1 1" "$out"
# S04 ismissing(datetime NaT)
out=$(ev "d=datetime('NaT'); fprintf('%d %d\n',ismissing(d),isnat(d));")
check S04 "1 1" "$out"
# S05 double(string(missing)) -> NaN
out=$(ev "fprintf('%d %d\n',isnan(double(string(missing))),double(\"12\")==12);")
check S05 "1 1" "$out"
# S06 table brace T{:,2} cellstr column
out=$(ev "T=table([1;2;3],{'a';'b';'c'},'VariableNames',{'N','S'}); x=T{:,2}; fprintf('%s %s %s\n',class(x),mat2str(size(x)),x{3});")
check S06 "cell [3 1] c" "$out"
# S07 cell2mat char preserves char
out=$(ev "x=cell2mat({'ab';'cd'}); fprintf('%s %s\n',class(x),x(2,:));")
check S07 "char cd" "$out"
# S08 struct2cell returns column cell
out=$(ev "fprintf('%s\n',mat2str(size(struct2cell(struct('a',1,'b',2)))));")
check S08 "[2 1]" "$out"
# S09 repmat preserves char/int/logical
out=$(ev "fprintf('%s %s %s\n',class(repmat('ab',1,3)),class(repmat(int8([1 2]),2,1)),class(repmat(true,2,2)));")
check S09 "char int8 logical" "$out"
# S10 circshift/fliplr/flipud preserve class
out=$(ev "fprintf('%s %s %s %s\n',class(circshift('abc',1)),circshift('abc',1),class(fliplr(logical([1 0]))),class(flipud(int8([1;2]))));")
check S10 "char cab logical int8" "$out"
# S11 sort/unique char
out=$(ev "s=sort('cab'); u=unique('cabca'); fprintf('%s %s %s %s\n',class(s),s,class(u),u);")
check S11 "char abc char abc" "$out"
# S12 integer class preserved in abs/sum/min/max
out=$(ev "fprintf('%s %s %s %s\n',class(abs(int8(-5))),class(sum(int8([1 2]))),class(min(int8([1 2]))),class(max(int8([1 2]))));")
check S12 "int8 int8 int8 int8" "$out"
# S13 cat logical
out=$(ev "x=cat(2,true,false); fprintf('%s %s\n',class(x),mat2str(x));")
check S13 "logical [true false]" "$out"
# S14 mat2str logical/char
out=$(ev "a=mat2str(logical([1 0])); b=mat2str('abc'); fprintf('%s|%s\n',a,b);")
check S14 "[true false]|'abc'" "$out"
# S15 sprintf flags/width/precision/%s numeric
out=$(ev "fprintf('%s|%s|%s|%s|%s|%s|%s\n',sprintf('%+d',5),sprintf('%05d',42),sprintf('%.3s','abcdef'),sprintf('%8s','ab'),sprintf('%#x',255),sprintf('%s',65),sprintf('% d',5));")
check S15 "+5|00042|abc|      ab|0xff|A| 5" "$out"
# S16 count string
out=$(ev "fprintf('%d %d\n',count('banana','a'),count(\"banana\",\"a\"));")
check S16 "3 3" "$out"
# S17 categorical missing constructor
out=$(ev "c=categorical({'a',missing,'b'}); fprintf('%d %d\n',isundefined(c(2)),ismissing(c(2)));")
check S17 "1 1" "$out"
# S18 det NaN real and Inf
out=$(ev "d=det([NaN 1;2 3]); fprintf('%d %d %d %d\n',isreal(d),isnan(d),isinf(det([Inf 1;2 3])),isinf(det([Inf 0;0 1])));")
check S18 "1 1 1 1" "$out"
# S19 rem(x,0)=NaN while mod(x,0)=x
out=$(ev "fprintf('%d %d %d\n',isnan(rem(5,0)),isnan(rem(-5,0)),mod(5,0)==5);")
check S19 "1 1 1" "$out"
# S20 asin(2)/acos(2) complex
out=$(ev "a=asin(2); b=acos(2); fprintf('%d %d\n',abs(a-(1.57079632679490+1.31695789692482i))<1e-9,abs(b+1.31695789692482i)<1e-9);")
check S20 "1 1" "$out"
# S21 nthroot negative even errors; odd works
out=$(ev "ok=false; try; nthroot(-16,4); catch; ok=true; end; fprintf('%d %d\n',ok,nthroot(-8,3)==-2);")
check S21 "1 1" "$out"
# S22 std/var/median empty -> NaN
out=$(ev "fprintf('%d %d %d\n',isnan(std([])),isnan(var([])),isnan(median([])));")
check S22 "1 1 1" "$out"
# S23 sign(Inf)
out=$(ev "fprintf('%g %g\n',sign(Inf),sign(-Inf));")
check S23 "1 -1" "$out"
# S24 xor truth table
out=$(ev "fprintf('%s\n',mat2str(double([xor(false,false) xor(false,true) xor(true,false) xor(true,true)])));")
check S24 "[0 1 1 0]" "$out"
# S25 unique rows
out=$(ev "fprintf('%s\n',mat2str(unique([1 2;1 2;3 4],'rows')));")
check S25 "[1 2;3 4]" "$out"
# S26 unique third output j orientation for row input
out=$(ev "[u,i,j]=unique([3 1 2 3]); fprintf('%s %s %s\n',mat2str(size(u)),mat2str(size(i)),mat2str(size(j)));")
check S26 "[1 3] [1 3] [1 4]" "$out"
# S27 save/load preserves table
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'N','S'}); save('$tmp/t.mat','T'); clear T; load('$tmp/t.mat'); fprintf('%s %s %s\n',class(T),mat2str(size(T)),T.S{2});")
check S27 "table [2 2] b" "$out"
# S28 timetable size/numel consistent with height
out=$(ev "tt=timetable(datetime(2020,1,[1;2]),[1;2],'VariableNames',{'A'}); fprintf('%s %d %d\n',mat2str(size(tt)),numel(tt),height(tt));")
check S28 "[2 1] 2 2" "$out"
# S29 fscanf with Inf dimension reads all data
printf '10 20 30\n40 50 60\n' > "$tmp/fs.txt"
out=$(ev "f=fopen('$tmp/fs.txt','r'); [A,n]=fscanf(f,'%d',[2 Inf]); fclose(f); f=fopen('$tmp/fs.txt','r'); [B,n2]=fscanf(f,'%d %d',[1 Inf]); fclose(f); fprintf('%d %s %d %s\n',n,mat2str(A),n2,mat2str(B));")
check S29 "6 [10 30 50;20 40 60] 6 [10 20 30 40 50 60]" "$out"
# S30 writetable/readtable xlsx headers and string column
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'N','S'}); writetable(T,'$tmp/t.xlsx'); X=readtable('$tmp/t.xlsx'); fprintf('%s %s %s\n',strjoin(X.Properties.VariableNames,','),class(X.S),X.S{2});")
check S30 "N,S cell b" "$out"
# S31 assert(cond,id,fmt,...) identifier/message
out=$(ev "try; assert(false,'my:assert','bad value %d',3); catch e; fprintf('%s|%s\n',e.identifier,e.message); end")
check S31 "my:assert|bad value 3" "$out"
# S32 classdef get.X/set.X ordinary and Dependent accessors
cat > "$tmp/s32.m" <<'M'
p = Prop(5); a = p.X; p.X = 7; b = p.X;
d = Dep(); c = d.X; d.X = 7; e = d.V; f = d.X;
fprintf('%g %g %g %g %g\n', a, b, c, e, f);
classdef Prop
  properties
    X
  end
  methods
    function obj = Prop(x)
      obj.X = x;
    end
    function v = get.X(obj)
      v = obj.X * 10;
    end
    function set.X(obj, v)
      obj.X = v + 1;
    end
  end
end
classdef Dep
  properties
    V = 1;
  end
  properties (Dependent)
    X
  end
  methods
    function v = get.X(obj)
      v = obj.V * 10;
    end
    function set.X(obj, v)
      obj.V = v + 1;
    end
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run s32.m 2>&1)
check S32 "50 80 10 8 80" "$out"
# S33 delete(listener) unregisters
cat > "$tmp/s33.m" <<'M'
l = Listener();
lh = addlistener(l, 'Ping', @(src, evt) src.bump());
l.fire(); c1 = l.Count;
delete(lh); l.fire(); c2 = l.Count;
fprintf('%d %d\n', c1, c2);
classdef Listener < handle
  properties
    Count = 0;
  end
  events
    Ping
  end
  methods
    function fire(obj)
      notify(obj, 'Ping');
    end
    function bump(obj)
      obj.Count = obj.Count + 1;
    end
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run s33.m 2>&1)
check S33 "1 1" "$out"
# S34 handle isa/superclass
cat > "$tmp/s34.m" <<'M'
h = Hnd(1);
fprintf('%d %s\n', isa(h, 'handle'), superclass(h));
classdef Hnd < handle
  properties
    X = 0;
  end
  methods
    function obj = Hnd(x)
      obj.X = x;
    end
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run s34.m 2>&1)
check S34 "1 handle" "$out"
# S35 datestr milliseconds token FFF
out=$(ev "fprintf('%s\n',datestr(datetime(2020,1,15,13,30,5),'HH:MM:SS.FFF'));")
check S35 "13:30:05.000" "$out"

# ---------------- E wave ----------------
# E01 sparse inv/trace/rank/norm/null (sparse norm defaults to Frobenius)
out=$(ev "A=sparse([1 0;0 2]); B=inv(A); N=null(sparse([1 2;2 4])); fprintf('%s %.15g %.15g %.15g %.15g %s\n',mat2str(full(B)),trace(A),rank(A),norm(A),norm(A,'fro'),mat2str(size(N)));")
check E01 "[1 0;0 0.5] 3 2 2.23606797749979 2.23606797749979 [2 1]" "$out"
# E02 singular backslash returns Inf/NaN instead of throwing
out=$(ev "x=[1 2;2 4]\\[1;2]; fprintf('%d\n',any(isnan(x))||any(isinf(x)));")
check E02 "1" "$out"
# E03 skewness flag and kurtosis dim/all
out=$(ev "fprintf('%d %d\n',abs(skewness([1 2 3 4 10],0)-1.69705627484771)<1e-9,isequal(kurtosis([1 2;3 4],1,2),[1;1]) && abs(kurtosis([1 2;3 4],1,'all')-1.64)<1e-12);")
check E03 "1 1" "$out"
# E04 quantile Method name-value
out=$(ev "fprintf('%g\n',quantile([1 2 3 4 5],0.5,'Method','exact'));")
check E04 "3" "$out"
# E05 repmat cell/string arrays
out=$(ev "a=repmat({1},1,2); b=repmat(\"a\",1,2); fprintf('%s %s %d %d\n',class(a),class(b),numel(a),numel(b));")
check E05 "cell string 2 2" "$out"
# E06 ones/zeros/eye class-name argument
out=$(ev "fprintf('%s %s %s\n',class(ones(2,2,'uint8')),class(zeros(2,2,'int32')),class(eye(2,'logical')));")
check E06 "uint8 int32 logical" "$out"
# E07 struct([]) empty struct array
out=$(ev "s=struct([]); fprintf('%d %d\n',isstruct(s),isempty(s));")
check E07 "1 1" "$out"
# E08 isfield cell query
out=$(ev "fprintf('%s\n',mat2str(isfield(struct('a',1),{'a','b'})));")
check E08 "[true false]" "$out"
# E09 string array literal with missing
out=$(ev "s=[\"a\",missing,\"b\"]; fprintf('%s %s %d\n',class(s),mat2str(size(s)),ismissing(s(2)));")
check E09 "string [1 3] 1" "$out"
# E10 mat2str complex
out=$(ev "fprintf('%s\n',mat2str(1+2i));")
check E10 "1+2i" "$out"
# E11 datevec multiple outputs
out=$(ev "[y,m,d,h,mn,s]=datevec(datetime(2020,1,15,13,30,5)); fprintf('%s\n',mat2str([y m d h mn s]));")
check E11 "[2020 1 15 13 30 5]" "$out"
# E12 calendarDuration days()/char()/between
out=$(ev "c=caldays(5); fprintf('%g %s %g\n',days(c),char(c),days(between(datetime(2020,1,1),datetime(2020,1,15))));")
check E12 "5 5d 14" "$out"
# E13 intersect/union/setdiff cellstr
out=$(ev "a=intersect({'a','b'},{'b','c'}); b=union({'a'},{'b'}); c=setdiff({'a','b'},{'b'}); fprintf('%s %s %s\n',strjoin(a,','),strjoin(b,','),strjoin(c,','));")
check E13 "b a,b a" "$out"
# E14 nargin/nargout on named function handle and name
cat > "$tmp/e14.m" <<'M'
fprintf('%g %g %g\n', nargin(@fact), nargout(@fact), nargin('fact'));
function r = fact(n)
  if n <= 1
    r = 1;
  else
    r = n * fact(n - 1);
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run e14.m 2>&1)
check E14 "1 1 1" "$out"
# E15 fopen missing returns -1
out=$(ev "fprintf('%d\n',fopen('$tmp/no_such_r7.txt','r')==-1);")
check E15 "1" "$out"
# E16 fread '*char' precision
printf 'abc' > "$tmp/ch.txt"
out=$(ev "f=fopen('$tmp/ch.txt','r'); c=fread(f,3,'*char')'; fclose(f); fprintf('%s %s\n',class(c),c);")
check E16 "char abc" "$out"
# E17 xlabel/ylabel return Text handles; get(gca,'XLabel') Text
out=$(ev "f=figure('Visible','off'); plot(1:3); hx=xlabel('Time'); hy=ylabel('Value'); xl=get(gca,'XLabel'); fprintf('%d %d %d %s %s\n',ishandle(hx),ishandle(hy),ishandle(xl),class(xl),xl.String); close(f);")
check E17 "1 1 1 Text Time" "$out"
# E18 Line XData/YData get
out=$(ev "f=figure('Visible','off'); p=plot([1 2 3],[4 5 6]); fprintf('%s %s\n',mat2str(get(p,'XData')),mat2str(get(p,'YData'))); close(f);")
check E18 "[1 2 3] [4 5 6]" "$out"
# E19 get(h) all properties struct
out=$(ev "f=figure('Visible','off'); p=plot(1:3); s=get(p); fprintf('%d\n',isstruct(s)); close(f);")
check E19 "1" "$out"
# E20 findobj
out=$(ev "f=figure('Visible','off'); plot(1:2); a=findobj(f,'Type','line'); fprintf('%d\n',numel(a)>=1); close(f);")
check E20 "1" "$out"
# E21 histogram class Histogram and Counts
out=$(ev "h=histogram([1 2 2 3]); fprintf('%s %s\n',class(h),mat2str(get(h,'Counts')));")
check E21 "Histogram [1 2 1]" "$out"
# E22 axes XGrid/Box get/set (note: R7 probe P21/P22 detail lines use unquoted
# identifiers and error in MATLAB too; the assertion itself is verified here)
out=$(ev "f=figure('Visible','off'); plot(1:3); grid on; box on; a=get(gca,'XGrid'); b=get(gca,'Box'); set(gca,'XGrid','off'); c=get(gca,'XGrid'); fprintf('%s %s %s\n',a,b,c); close(f);")
check E22 "on on off" "$out"
# E23 tiledlayout preserves old line handle for set
out=$(ev "f=figure('Visible','off'); p=plot(1:3); tiledlayout(1,2); set(p,'LineWidth',2); fprintf('%d %g\n',ishandle(p),get(p,'LineWidth')); close(f);")
check E23 "1 2" "$out"
# E24 assignin('base')/evalin('caller')
cat > "$tmp/e24.m" <<'M'
assignin('base', 'q', 9);
a = exist('q', 'var') == 1 && q == 9;
r7_call();
b = exist('cy', 'var') == 1 && cy == 11;
fprintf('%d %d\n', a, b);
function r7_call()
  evalin('caller', 'cy = 11;');
end
M
out=$(cd "$tmp" && "$bin_abs" run e24.m 2>&1)
check E24 "1 1" "$out"
# E25 nested closure with arguments
cat > "$tmp/e25.m" <<'M'
h = make_adder(10);
fprintf('%g\n', h(5));
function h = make_adder(k)
  function r = add(x)
    r = x + k;
  end
  h = @add;
end
M
out=$(cd "$tmp" && "$bin_abs" run e25.m 2>&1)
check E25 "15" "$out"

# ---------------- D wave ----------------
# D01 disp(char matrix) prints rows
out=$(ev "s=evalc('disp([''ab'';''cd''])'); fprintf('%d\n',strcmp(s,sprintf('ab\ncd\n')));")
check D01 "1" "$out"
# D02 mat2str Inf casing
out=$(ev "fprintf('%s|%s\n',mat2str([1 Inf]),mat2str([-Inf 2]));")
check D02 "[1 Inf]|[-Inf 2]" "$out"
# D03 --jit rejects invalid values (exit code 2)
out=$("$bin_abs" --jit bogus eval "1+1" 2>&1); rc=$?
if [ "$rc" -ne 0 ]; then check D03a "nonzero" "nonzero"; else check D03a "nonzero" "rc=0:$out"; fi
check_has D03b "invalid --jit" "$out"
out=$("$bin_abs" --jit maybe eval "2+2" 2>&1); rc=$?
if [ "$rc" -ne 0 ]; then check D03c "nonzero" "nonzero"; else check D03c "nonzero" "rc=0:$out"; fi
out=$("$bin_abs" --jit on eval "s=1+1; fprintf('%d\n',s);" 2>&1)
check D03d "2" "$out"
# D04 bench perf totals consistent with cases list
out=$("$bin_abs" bench --suite perf --json 2>&1)
d04=$(printf '%s' "$out" | python3 -c 'import json,sys
d=json.load(sys.stdin)
m={x["name"]:x["value"] for x in d.get("metrics",[])}
n=len(d.get("cases",[]))
ok = m.get("cases_total")==n and m.get("cases_passed")==n and abs(m.get("pass_rate",0)-1.0)<1e-12
print("ok" if ok else "total=%s passed=%s rate=%s cases=%s" % (m.get("cases_total"),m.get("cases_passed"),m.get("pass_rate"),n))' 2>&1)
check D04 "ok" "$d04"
# D05 run script -- args injected into varargin
cat > "$tmp/scriptargs.m" <<'M'
fprintf('n=%d\n', numel(varargin));
for i = 1:numel(varargin)
  fprintf('%d:%s\n', i, varargin{i});
end
M
out=$(cd "$tmp" && "$bin_abs" run scriptargs.m -- a b 2>&1)
check D05 "$(printf 'n=2\n1:a\n2:b')" "$out"

echo "r7_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
