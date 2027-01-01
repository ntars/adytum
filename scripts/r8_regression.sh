#!/usr/bin/env bash
# R8 blind-test regression assertions (97 defects: P=1, S=53, E=40, D=3).
# Usage: bash scripts/r8_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r8_regression: no adytum binary" >&2; exit 2; }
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

# S01
out=$(ev "d=datetime(2020,1,[1;2;3]); fprintf('%s %s %s\\n',class(d),mat2str(size(d)),mat2str(day(d)'));")
check S01 "datetime [3 1] [1 2 3]" "$out"
# S02
out=$(ev "fprintf('%s\\n',mat2str(ismissing([datetime('NaT') datetime(2020,1,1)])));")
check S02 "[true false]" "$out"
# S03
out=$(ev "d=datetime('NaT'); fprintf('%d %d %d\\n',isnan(year(d)),isnan(month(d)),ismissing(d));")
check S03 "1 1 1" "$out"
# S05
out=$(ev "c=categorical({'x',[],'y'}); fprintf('%s %d %d\\n',strjoin(categories(c),','),isundefined(c(2)),numel(c));")
check S05 "x,y 1 3" "$out"
# S06
out=$(ev "c=categorical({'b';'a'}); x=categories(c); fprintf('%s %s\\n',mat2str(size(x)),strjoin(x,','));")
check S06 "[2 1] a,b" "$out"
# S07
out=$(ev "T=table([1;2;1;2],[10;20;30;40],'VariableNames',{'G','V'}); G=groupsummary(T,'G',@mean); v=G.(G.Properties.VariableNames{3}); fprintf('%s\\n',mat2str(v'));")
check S07 "[20 30]" "$out"
# S08
out=$(ev "T=table([1;2;1;2],[10;20;30;40],'VariableNames',{'G','V'}); G=groupsummary(T,'G',@mean); fprintf('%s %s %s %s\\n',class(G),mat2str(size(G)),mat2str(G.G'),mat2str(G.mean_V'));")
check S08 "table [2 3] [1 2] [20 30]" "$out"
# S09
out=$(ev "T=table([1;2],{'a';'b'},'VariableNames',{'N','S'}); S=table2struct(T); fprintf('%s %s %d %s\\n',class(S),mat2str(size(S)),S(2).N,S(2).S);")
check S09 "struct [2 1] 2 b" "$out"
# S10
out=$(ev "A=timetable([1;2],[10;20]); B=timetable([2;3],[200;300]); C=synchronize(A,B); fprintf('%s %s %s\\n',class(C),mat2str(C.Time'),mat2str(C.DataA'));")
check S10 "timetable [1 2 3] [10 20 NaN]" "$out"
# S11
out=$(ev "f=[tempname() '.tsv']; filewrite(f,sprintf('1\\t2\\n3\\t4\\n')); M=readmatrix(f); delete(f); fprintf('%s\\n',mat2str(M));")
check S11 "[1 2;3 4]" "$out"
# S12
out=$(ev "ok=0; try; xlsxwrite([tempname() '.xls'],[1 2]); catch; ok=1; end; fprintf('%d\\n',ok);")
check S12 "1" "$out"
# S13
out=$(ev "f=[tempname() '.txt']; filewrite(f,'中文'); s=fileread(f); delete(f); fprintf('%d %s\\n',strlength(s),s);")
check S13 "2 中文" "$out"
# S14
out=$(ev "f=[tempname() '.xlsx']; writecell({'a',1;'b',2},f); ok=isfile(f); sz=0; try; C=readcell(f); sz=1; catch; end; delete(f); fprintf('%d %d\\n',ok,sz);")
check S14 "1 1" "$out"
# S15
out=$(ev "fprintf('%d %s\\n',length(sprintf('a\\\\b')),sprintf('a\\\\b'));")
check S15 "3 a\\b" "$out"
# S16
out=$(ev "fprintf('%s\\n',class(rat(0.75)));")
check S16 "char" "$out"
# S17
out=$(ev "x=eps(0); fprintf('%s %d\\n',class(x),isempty(x));")
check S17 "double 0" "$out"
# S18
out=$(ev "fprintf('%d\\n',eps(single(1))==single(2^-23));")
check S18 "1" "$out"
# S19
out=$(ev "fprintf('%d %d\\n',bitset(uint8(15),3,0),bitset(uint8(5),2,1));")
check S19 "11 7" "$out"
# S20
out=$(ev "ok=0; try; realpow(-1,0.5); catch; ok=1; end; fprintf('%d\\n',ok);")
check S20 "1" "$out"
# S22
out=$(ev "s=struct('a',{}); fprintf('%s %d %d\\n',mat2str(size(s)),isempty(s),isfield(s,'a'));")
check S22 "[0 0] 1 1" "$out"
# S25
out=$(ev "warning('hello %d',7); [m,id]=lastwarn(); fprintf('[%s][%s]\\n',m,id);" | tail -1)
check S25 "[hello 7][]" "$out"
# S26
out=$(ev "s=struct('b',2,'a',1,'c',3); t=orderfields(s,{'c','a','b'}); f=fieldnames(t); fprintf('%s%s%s\\n',f{1},f{2},f{3});")
check S26 "cab" "$out"
# S27
out=$(ev "C={1,2;3,4}; s=cell2struct(C,{'a','b'},2); fprintf('%s %g %g\\n',mat2str(size(s)),s(1).a,s(1).b);")
check S27 "[2 1] 1 2" "$out"
# S28
out=$(ev "x=cell2mat({true,false}); fprintf('%s %s\\n',class(x),mat2str(x));")
check S28 "logical [true false]" "$out"
# S29
out=$(ev "c=num2cell('abc'); fprintf('%s %s\\n',class(c{2}),c{2});")
check S29 "char b" "$out"
# S30
out=$(ev "fprintf('%s %s %s %s %s\\n',class(abs(int8(-5))),class(sum(int8([1 2]))),class(min(int8([1 2]))),class(max(int8([1 2]))),class(cumsum(int8([1 2]))));")
check S30 "int8 int8 int8 int8 int8" "$out"
# S31
out=$(ev "ok=0; try; x=inv([1 2;2 4]); ok=all(~isfinite(x(:))); catch; ok=0; end; fprintf('%d\\n',ok);")
check S31 "1" "$out"
# S32
out=$(ev "fprintf('%s %s %s %s\\n',mat2str(diff([1 3 6 10])),mat2str(diff([1 3;4 8])),mat2str(diff([1 4 9 16],2)),mat2str(diff([1 4 9 16],3)));")
check S32 "[2 3 4] [3 5] [2 2] 0" "$out"
# S33
out=$(ev "x=fillmissing([1 NaN 3],'linear'); fprintf('%s %s\\n',mat2str(size(x)),mat2str(x));")
check S33 "[1 3] [1 2 3]" "$out"
# S34
out=$(ev "x=rmmissing([1 NaN 3]); y=rmmissing([1 2;NaN 3]); fprintf('%s %s | %s %s\\n',mat2str(size(x)),mat2str(x),mat2str(size(y)),mat2str(y));")
check S34 "[1 2] [1 3] | [1 2] [1 2]" "$out"
# S35
out=$(ev "a=isoutlier([1 2 3 100]); b=rmoutliers([1 2 3 100]); fprintf('%s %s | %s %s\\n',mat2str(size(a)),mat2str(a),mat2str(size(b)),mat2str(b));")
check S35 "[1 4] [false false false true] | [1 3] [1 2 3]" "$out"
# S36
out=$(ev "a=movmax([1 3 2 5],3); b=movmin([1 3 2 5],3); fprintf('%s %s | %s %s\\n',mat2str(size(a)),mat2str(a),mat2str(size(b)),mat2str(b));")
check S36 "[1 4] [3 3 5 5] | [1 4] [1 1 2 2]" "$out"
# S37
out=$(ev "fprintf('%d %d %d %d\\n',abs(erf(0))<1e-15,abs(erf(Inf)-1)<1e-15,abs(erfc(0)-1)<1e-15,abs(erfinv(0.5)-0.47693627620447)<1e-9);")
check S37 "1 1 1 1" "$out"
# S38
out=$(ev "n=histc([1 2 2 3],[1 2 3]); fprintf('%s %s\\n',mat2str(size(n)),mat2str(n));")
check S38 "[1 3] [1 2 1]" "$out"
# S39
out=$(ev "fprintf('%d %d %d %d\\n',count('banana','a'),count('banana','a'),count('banana','an'),count('aaaa','aa'));")
check S39 "3 3 2 2" "$out"
# S40
out=$(ev "fprintf('%s %s %d %d %d\\n',mat2str(contains({'a','bc'},'b')),mat2str(startsWith({'abc','xbc'},'ab')),contains('abc','B','IgnoreCase',true),endsWith(\"abc\",\"bc\"),contains(\"abc\",\"z\"));")
check S40 "[false true] [true false] 1 1 0" "$out"
# S41
out=$(ev "x=matches(\"abc\",[\"abc\",\"x\"]); fprintf('%s %s\\n',mat2str(size(x)),mat2str(x));")
check S41 "[1 1] true" "$out"
# S42
out=$(ev "A=strjust(['a  ';'bb '],'right'); fprintf('%s %s\\n',class(A),mat2str(size(A)));")
check S42 "char [2 3]" "$out"
# S43
out=$(ev "x=extractBefore(\"abc\",\"c\"); fprintf('%s %s %s\\n',class(x),mat2str(size(x)),x);")
check S43 "string [1 1] ab" "$out"
# S44
out=$(ev "ok=0; try; s=\"hello\"; x=s(2:4); catch; ok=1; end; fprintf('%d\\n',ok);")
check S44 "1" "$out"
# S45
out=$(ev "fprintf('%s %s\\n',class(compose('%d-%s',5,'a')),compose('%d-%s',5,'a'));")
check S45 "string 5-a" "$out"
# S46
out=$(ev "s=split(\"a,b,c\",\",\"); j=join([\"a\",\"b\"],\"-\"); fprintf('%s %s %s\\n',class(s),mat2str(size(s)),j);")
check S46 "string [1 3] a-b" "$out"
# S47
out=$(ev "f=figure('Visible','off','Name','MyFig','Color',[1 0 0]); fprintf('%s %s\\n',get(f,'Name'),mat2str(get(f,'Color'))); close(f);")
check S47 "MyFig [1 0 0]" "$out"
# S48
out=$(ev "f=figure('Visible','off'); h=plot([1 2;3 4;5 6]); fprintf('%d %d %s\\n',numel(h),ishandle(h(1)),mat2str(get(h(2),'YData'))); close(f);")
check S48 "2 1 [2 4 6]" "$out"
# S49
out=$(ev "f=figure('Visible','off'); h1=plot(1:2); hold on; h2=plot(3:4); ch=get(gca,'Children'); fprintf('%d %d\\n',numel(ch),ch(1)==h2); close(f);")
check S49 "2 1" "$out"
# S50
out=$(ev "f=figure('Visible','off'); plot(1:3); set(gca,'Position',[0.1 0.1 0.8 0.8]); fprintf('%s\\n',mat2str(get(gca,'Position'))); close(f);")
check S50 "[0.1 0.1 0.8 0.8]" "$out"
# S51
out=$(ev "f=figure('Visible','off'); h=plot(1:3); set(h,'Color',[0 0.5 1]); ok=isequal(get(h,'Color'),[0 0.5 1]); close(f); fprintf('%d\\n',ok);")
check S51 "1" "$out"
# S52
out=$(ev "v1=1; s=evalc('w=who();'); fprintf('%s|%d\\n',class(w),numel(w));")
check S52 "cell|1" "$out"
# S53
out=$(ev "close all; f=gcf(); ok=ishandle(f); if ok, close(f); end; fprintf('%d\\n',ok);")
check S53 "1" "$out"
# E01
out=$(ev "变量=5; fprintf('%d\\n',变量);")
check E01 "5" "$out"
# E02
out=$(ev "T=table([1;2;3],{'a';'b';'c'},'VariableNames',{'N','S'}); T{1,1}=7; fprintf('%d\\n',T{1,1});")
check E02 "7" "$out"
# E03
out=$(ev "c=dateshift(datetime(2020,1,15),'next','day'); fprintf('%d\\n',day(c));")
check E03 "16" "$out"
# E04
out=$(ev "tt=timetable(datetime(2020,1,[3;1;2]),[30;10;20]); tt=ttsort(tt); fprintf('%s %s\\n',mat2str(day(tt.Time)'),mat2str(tt.Data'));")
check E04 "[1 2 3] [10 20 30]" "$out"
# E05
out=$(ev "fprintf('%d %d\\n',norm(normalize([1 2 3])-[-1 0 1])<1e-12,norm(normalize([1 2 3],'range')-[0 0.5 1])<1e-12);")
check E05 "1 1" "$out"
# E06
out=$(ev "ok=0; try; cellfun(@(x) [x x],{1,2}); catch; ok=1; end; fprintf('%d\\n',ok);")
check E06 "1" "$out"
# E08
out=$(ev "fprintf('%d %d %d\\n',nargin('plus'),nargin('minus'),nargin('mtimes'));")
check E08 "2 2 2" "$out"
# E10
out=$(ev "ok=0; try; s=rmfield(struct('a',1,'b',2,'c',3),{'a','c'}); ok=isfield(s,'b')&&~isfield(s,'a'); catch; end; fprintf('%d\\n',ok);")
check E10 "1" "$out"
# E11
out=$(ev "ok=0; try; c=struct2cell(struct('a',{1,2})); ok=iscell(c); catch; end; fprintf('%d\\n',ok);")
check E11 "1" "$out"
# E12
out=$(ev "a=intersect({'a','b'},{'b','c'}); b=union({'a'},{'b'}); c=setdiff({'a','b'},{'b'}); d=setxor({'a','b'},{'b','c'}); fprintf('%s %s %s %s\\n',strjoin(a,','),strjoin(b,','),strjoin(c,','),strjoin(d,','));")
check E12 "b a,b a a,c" "$out"
# E13
out=$(ev "[R,p]=chol([1 2;2 1]); fprintf('%d\\n',p>0);")
check E13 "1" "$out"
# E14
out=$(ev "fprintf('%d\\n',matches(\"abc\",\"ABC\",'IgnoreCase',true));")
check E14 "1" "$out"
# E15
out=$(ev "fprintf('[%s][%s]\\n',strip('  ab  ','left'),strip('  ab  ','right'));")
check E15 "[ab  ][  ab]" "$out"
# E16
out=$(ev "f=figure('Visible','off'); fprintf('%d %s %s\\n',ishandle(f),get(f,'Visible'),get(f,'Name')); close(f);")
check_has E16 "1 off" "$out"
# E17
out=$(ev "f=figure('Visible','off'); plot3(1:2,1:2,1:2); hz=zlabel('Z'); fprintf('%d %s\\n',ishandle(hz),get(gca,'ZLabel').String); close(f);")
check E17 "1 Z" "$out"
# E18
out=$(ev "f=figure('Visible','off'); plot(1:3,'DisplayName','A'); h=legend('A'); fprintf('%d\\n',ishandle(h)); close(f);")
check E18 "1" "$out"
# E19
out=$(ev "f=figure('Visible','off'); colormap(gray(4)); C=get(f,'Colormap'); fprintf('%s\\n',mat2str(size(C))); close(f);")
check E19 "[4 3]" "$out"
# E20
out=$(ev "f=figure('Visible','off'); h=scatter([1 2 3],[4 5 6]); fprintf('%d %s\\n',ishandle(h),mat2str(get(h,'XData'))); close(f);")
check E20 "1 [1 2 3]" "$out"
# E21
out=$(ev "f=figure('Visible','off'); h=plot3(1:3,2:4,3:5); fprintf('%s\\n',mat2str(get(h,'ZData'))); close(f);")
check E21 "[3 4 5]" "$out"
# E22
out=$(ev "f=figure('Visible','off'); h=imagesc(magic(4)); fprintf('%d %d\\n',ishandle(h),isequal(get(h,'CData'),magic(4))); close(f);")
check E22 "1 1" "$out"
# E23
out=$(ev "f=figure('Visible','off'); h=text(1,2,'hi'); fprintf('%s %s %d\\n',class(h),get(h,'String'),ishandle(h)); close(f);")
check E23 "Text hi 1" "$out"
# E24
out=$(ev "f=figure('Visible','off'); h1=patch([0 1 1],[0 0 1],'r'); h2=rectangle('Position',[0 0 1 1]); fprintf('%d %d\\n',ishandle(h1),ishandle(h2)); close(f);")
check E24 "1 1" "$out"
# E25
out=$(ev "f=figure('Visible','off'); h1=plot(1:2); hold on; h2=plot(3:4); L=findobj(f,'Type','line'); A=findobj(f,'Type','axes'); fprintf('%d %d %d\\n',numel(L),numel(A),ishandle(h1)&&ishandle(h2)); close(f);")
check E25 "2 1 1" "$out"
# E26
out=$(ev "f=figure('Visible','off'); h=plot(1:2); set(h,'Tag','mytag'); r=findobj(f,'Tag','mytag'); fprintf('%d %d\\n',numel(r),r(1)==h); close(f);")
check E26 "1 1" "$out"
# E27
out=$(ev "f=figure('Visible','off'); plot(1:3); h=title('Hello'); set(h,'FontSize',14); fprintf('%s %g\\n',get(h,'String'),get(h,'FontSize')); close(f);")
check E27 "Hello 14" "$out"
# E28
out=$(ev "f=figure('Visible','off'); plot(1:3); fprintf('%d\\n',numel(get(f,'Children'))>=1); close(f);")
check E28 "1" "$out"
# E29
out=$(ev "f=figure('Visible','off'); plot(1:3); axis off; fprintf('%s\\n',get(gca,'Visible')); close(f);")
check E29 "off" "$out"
# E30
out=$(ev "f=figure('Visible','off'); h=plotmatrix(magic(4)); n=numel(h); close(f); fprintf('%d\\n',n>0);")
check E30 "1" "$out"
# E31
out=$(ev "f=figure('Visible','off'); plot(1:3); ok=0; try; v=get(gca,'XDir'); ok=~isempty(v); catch; end; close(f); fprintf('%d\\n',ok);")
check E31 "1" "$out"
# E32
out=$(ev "f=figure('Visible','off'); plot(1:3); ok=0; try; set(gca,'XTickLabel',{'a','b','c'}); ok=~isempty(get(gca,'XTickLabel')); catch; end; close(f); fprintf('%d\\n',ok);")
check E32 "1" "$out"
# E33
out=$(ev "f=figure('Visible','off'); plot(1:3); p=[tempname() '.fig']; ok=0; try; savefig(f,p); ok=isfile(p); delete(p); catch; end; close(f); fprintf('%d\\n',ok);")
check E33 "1" "$out"
# E34
out=$(ev "f=figure('Visible','off'); plot(1:3); ok=0; try; h=xline(2,'--r','lbl'); ok=ishandle(h); catch; end; close(f); fprintf('%d\\n',ok);")
check E34 "1" "$out"
# E35
out=$(ev "f=figure('Visible','off'); plot(1:3); ok=0; try; h=annotation('textbox',[0.1 0.1 0.2 0.2],'String','hi'); ok=ishandle(h); catch; end; close(f); fprintf('%d\\n',ok);")
check E35 "1" "$out"
# E36
out=$(ev "f=figure('Visible','off'); ok=0; try; set(f,'Position',[100 100 640 480]); ok=isequal(get(f,'Position'),[100 100 640 480]); catch; end; close(f); fprintf('%d\\n',ok);")
check E36 "1" "$out"
# E40
out=$(ev "f=[tempname() '.txt']; dlmwrite(f,[1.5 -2;3 4],',','precision','%.2f'); s=fileread(f); delete(f); fprintf('%d %d\\n',contains(s,'1.50'),contains(s,'-2.00'));")
check E40 "1 1" "$out"
# D01
out=$(ev "d=[tempname() '_dir']; mkdir(d); f=fullfile(d,'a.txt'); filewrite(f,'x'); L=dir(d); ok=isfile(f)&&isfolder(d); rmdir(d,'s'); fprintf('%d %d %d\\n',ok,numel(L)>=2,isfolder(d));")
check D01 "1 1 0" "$out"
# D03
out=$(ev "f=figure('Visible','off'); h=plot(1:3); fprintf('%g\\n',get(h,'LineWidth')); close(f);")
check D03 "0.5" "$out"

# ---------------- special multi-file / CLI checks ----------------
# P01 classdef object array assignment
cat > "$tmp/CV.m" <<'M'
classdef CV
  properties, x = 0, y = 0, end
  methods
    function obj = CV(x,y)
      if nargin>0, obj.x=x; end
      if nargin>1, obj.y=y; end
    end
  end
end
M
cat > "$tmp/p01.m" <<'M'
v(1) = CV(1,2);
fprintf('%d %d\n', numel(v), v(1).x);
M
out=$(cd "$tmp" && "$bin_abs" run p01.m 2>&1)
check P01 "1 1" "$out"

# S21 double(enum) returns the numeric value
cat > "$tmp/Mode.m" <<'M'
classdef Mode
  enumeration
    Slow, Fast
  end
end
M
cat > "$tmp/s21.m" <<'M'
c = Mode.Fast; x = double(c);
fprintf('%d %d\n', isnumeric(x), x);
M
out=$(cd "$tmp" && "$bin_abs" run s21.m 2>&1)
check S21 "1 2" "$out"

# S23 nested closures share parent state
cat > "$tmp/s23.m" <<'M'
[inc,getv] = make_acc();
inc(5); inc(3);
fprintf('%d\n', getv());
function [inc, getv] = make_acc()
  total = 0;
  inc = @(n) add(n);
  getv = @() val();
  function add(n)
    total = total + n;
  end
  function v = val()
    v = total;
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run s23.m 2>&1)
check S23 "8" "$out"

# S24 same-named nested functions in different parents stay separate
cat > "$tmp/s24.m" <<'M'
d1 = dup_outer1(10); d2 = dup_outer2(20);
fprintf('%d %d\n', d1(1), d2(1));
function h = dup_outer1(k)
  h = @(x) inner(x);
  function v = inner(x)
    v = x + k;
  end
end
function h = dup_outer2(k)
  h = @(x) inner(x);
  function v = inner(x)
    v = x * k;
  end
end
M
out=$(cd "$tmp" && "$bin_abs" run s24.m 2>&1)
check S24 "11 20" "$out"

# S04 weekday: MATLAB default form is 'short'; the long form gives the full name
out=$(ev "d=datetime(2020,1,1); [n,name]=weekday(d); [~,lname]=weekday(d,'long'); fprintf('%d %s %s %d\n',n,name,lname,weekday(datetime(2020,1,5)));")
check S04 "4 Wed Wednesday 1" "$out"

# E07 builtin argument/output count validation
out=$(ev "ok=0; try; sin(1,2); catch e; ok=1; end; ok2=0; try; [a,b]=sin(0); catch e2; ok2=1; end; fprintf('%d %d\n',ok,ok2);")
check E07 "1 1" "$out"

# E09 call/index on expression results
cat > "$tmp/CMid.m" <<'M'
classdef CMid
  methods
    function r = who(obj)
      r = 'mid';
    end
  end
end
M
cat > "$tmp/e09.m" <<'M'
f=@(x) x+1; c={f}; y=c{1}(5);
o=CMid();
fprintf('%d %s\n', y, o.who());
M
out=$(cd "$tmp" && "$bin_abs" run e09.m 2>&1)
check E09 "6 mid" "$out"

# E37 inherited private property stays private
cat > "$tmp/Base.m" <<'M'
classdef Base
  properties (Access=private), p2 = 9, end
end
M
cat > "$tmp/Sub.m" <<'M'
classdef Sub < Base
  properties, q = 1, end
end
M
cat > "$tmp/e37.m" <<'M'
s = Sub();
try
  z = s.p2;
  fprintf('leak\n');
catch e
  fprintf('%s\n', e.identifier);
end
M
out=$(cd "$tmp" && "$bin_abs" run e37.m 2>&1)
check E37 "Adytum:AccessViolation" "$out"

# E38 deleting one listener leaves the others active
cat > "$tmp/Emitter.m" <<'M'
classdef Emitter < handle
  properties
    Count = 0
  end
  events
    Ping
  end
  methods
    function bump(obj)
      obj.Count = obj.Count + 1;
    end
    function fire(obj)
      notify(obj, 'Ping');
    end
  end
end
M
cat > "$tmp/e38.m" <<'M'
e = Emitter();
l1 = addlistener(e, 'Ping', @(s,ev) s.bump());
l2 = addlistener(e, 'Ping', @(s,ev) s.bump());
e.fire();
delete(l1);
e.fire();
fprintf('%d\n', e.Count);
M
out=$(cd "$tmp" && "$bin_abs" run e38.m 2>&1)
check E38 "3" "$out"

# E39 UTF-8 BOM source file is accepted
printf '\xef\xbb\xbf' > "$tmp/bom.m"
cat >> "$tmp/bom.m" <<'M'
x=42;
fprintf('%d\n',x);
M
out=$(cd "$tmp" && "$bin_abs" run bom.m 2>&1)
check E39 "42" "$out"

# D02 pkg remove of a missing package fails
out=$("$bin_abs" pkg remove nosuchpkg 2>&1); rc=$?
check D02 "1" "$rc"
check_has D02 "not installed" "$out"

echo "r8_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
