#!/usr/bin/env bash
# R9 blind-test regression assertions (partial wave: S01-S22 subset + E25-E32).
# Usage: bash scripts/r9_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r9_regression: no adytum binary" >&2; exit 2; }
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
ev() { "$bin_abs" eval "$1" 2>&1; }

# S01 strjust alignment modes and column-major layout
out=$(ev "s=strjust(['a  ';'bb '],'right'); fprintf('%s\n',mat2str(double(s)));")
check S01r "[32 32 97;32 98 98]" "$out"
out=$(ev "s=strjust(['a  ';'bb '],'left'); fprintf('%s\n',mat2str(double(s)));")
check S01l "[97 32 32;98 98 32]" "$out"
out=$(ev "s=strjust(['a  ';'bb '],'center'); fprintf('%s\n',mat2str(double(s)));")
check S01c "[32 97 32;98 98 32]" "$out"
# S02 strip(str, chars)
out=$(ev "fprintf('[%s]\n',strip('xxabxx','x'));")
check S02 "[ab]" "$out"
# S03 interp1 previous/next
out=$(ev "fprintf('%s %s\n',mat2str(interp1([1 2 3],[10 20 30],[1.5 2.5],'previous')),mat2str(interp1([1 2 3],[10 20 30],[1.5 2.5],'next')));")
check S03 "[10 20] [20 30]" "$out"
# S04 medfilt1 zero-padded boundary and row orientation
out=$(ev "y=medfilt1([1 9 2 8 3],3); fprintf('%s %s\n',mat2str(size(y)),mat2str(y));")
check S04 "[1 5] [1 2 8 3 3]" "$out"
# S05 sgolayfilt row orientation
out=$(ev "fprintf('%s\n',mat2str(size(sgolayfilt([1 2 3 4 5 6],2,5))));")
check S05 "[1 6]" "$out"
# S06 movmean/movsum even window
out=$(ev "fprintf('%s | %s\n',mat2str(movmean([1 2 3 4],2)),mat2str(movsum([1 2 3 4],2)));")
check S06 "[1 1.5 2.5 3.5] | [1 3 5 7]" "$out"
# S07 histcounts edges orientation
out=$(ev "[c,e]=histcounts([1 2 3],[0 2 4]); fprintf('%s %s %s\n',mat2str(size(c)),mat2str(size(e)),mat2str(e));")
check S07 "[1 2] [1 3] [0 2 4]" "$out"
# S08 unique 'last' indices
out=$(ev "[u,i]=unique([1 2 1 3 2],'last'); fprintf('%s %s\n',mat2str(u),mat2str(i));")
check S08 "[1 2 3] [3 5 4]" "$out"
# S11 sprintf %d for NaN/Inf/non-integer
out=$(ev "fprintf('[%s][%s]\n',sprintf('%d',NaN),sprintf('%d',Inf));")
check S11 "[NaN][Inf]" "$out"
# S19 split collapses consecutive delimiters by default
out=$(ev "fprintf('%d\n',numel(split(\"a,,b\",\",\")));")
check S19 "2" "$out"
# S22 removevars with a cellstr of names
out=$(ev "T=table([1;2],[3;4],'VariableNames',{'A','B'}); U=removevars(T,{'A'}); fprintf('%s %s\n',strjoin(U.Properties.VariableNames,','),mat2str(size(U)));")
check S22 "B [2 1]" "$out"
# E25 figure Number/Tag/UserData
out=$(ev "f=figure('Visible','off'); set(f,'Tag','t1'); fprintf('%d %s\n',get(f,'Number'),get(f,'Tag')); close(f);")
check E25 "1 t1" "$out"
# E26 axes XScale/YScale/Tag/Units/NextPlot/Color/DataAspectRatio
out=$(ev "f=figure('Visible','off'); plot(1:3); set(gca,'XScale','log'); set(gca,'Tag','ax'); fprintf('%s %s %s %s\n',get(gca,'XScale'),get(gca,'YScale'),get(gca,'Tag'),get(gca,'NextPlot')); close(f);")
check E26 "log linear ax replace" "$out"
# E27 line XData/YData set and Visible get
out=$(ev "f=figure('Visible','off'); h=plot(1:2); set(h,'YData',[5 6]); set(h,'XData',[7 8]); fprintf('%s %s %s\n',mat2str(get(h,'YData')),mat2str(get(h,'XData')),get(h,'Visible')); close(f);")
check E27 "[5 6] [7 8] on" "$out"
# E28 Text Position set/get
out=$(ev "f=figure('Visible','off'); h=text(1,2,'hi'); set(h,'Position',[3 4]); fprintf('%s\n',mat2str(get(h,'Position'))); close(f);")
check E28 "[3 4]" "$out"
# E29 ishold and cla
out=$(ev "f=figure('Visible','off'); plot(1:3); hold on; a=ishold; cla; fprintf('%d %d\n',a,numel(get(gca,'Children'))); close(f);")
check E29 "1 0" "$out"
# E30 set(h, struct)
out=$(ev "f=figure('Visible','off'); plot(1:3); set(gca,struct('YLim',[0 5])); fprintf('%s\n',mat2str(get(gca,'YLim'))); close(f);")
check E30 "[0 5]" "$out"
# E32 histogram Values alias of Counts
out=$(ev "f=figure('Visible','off'); h=histogram([1 1 2]); fprintf('%s\n',mat2str(get(h,'Values'))); close(f);")
check E32 "[2 1]" "$out"

# S09 intersect(...,'rows') ia/ib outputs
out=$(ev "[c,ia,ib]=intersect([1 2;3 4],[3 4;5 6],'rows'); fprintf('%s %s %s\n',mat2str(c),mat2str(ia),mat2str(ib));")
check S09 "[3 4] 2 1" "$out"
# S10 ismember(...,'rows')
out=$(ev "[tf,loc]=ismember([1 2;3 4],[3 4;1 2],'rows'); fprintf('%s %s\n',mat2str(tf),mat2str(loc));")
check S10 "[true;true] [2;1]" "$out"
# S13 cell2table(...,'RowNames',...)
out=$(ev "T=cell2table({1,'a';2,'b'},'VariableNames',{'N','S'},'RowNames',{'r1','r2'}); fprintf('%d %s\n',numel(T.Properties.RowNames),strjoin(T.Properties.RowNames,','));")
check S13 "2 r1,r2" "$out"
# S14 readtable(...,'ReadRowNames',true)
out=$(ev "fid=fopen('$tmp/rn.csv','w'); fprintf(fid,'Row,Val\nr1,10\nr2,20\n'); fclose(fid); T=readtable('$tmp/rn.csv','ReadRowNames',true); fprintf('%s %d\n',strjoin(T.Properties.RowNames,','),numel(T.Properties.RowNames));")
check S14 "r1,r2 2" "$out"
# S15 readtable(...,'PreserveVariableNames',true)
out=$(ev "fid=fopen('$tmp/vpres.csv','w'); fprintf(fid,'My Col,2nd\n1,2\n'); fclose(fid); T=readtable('$tmp/vpres.csv','PreserveVariableNames',true); fprintf('%s\n',strjoin(T.Properties.VariableNames,','));")
check S15 "My Col,2nd" "$out"

# S16 datetime component overflow normalization (incl. E09)
out=$(ev "d=datetime(2020,1,1,0,70,0); fprintf('%d %d | ',hour(d),minute(d)); d=datetime(2020,13,1); fprintf('%d-%d-%d | ',year(d),month(d),day(d)); d=datetime(2020,1,32); fprintf('%d-%d-%d | ',year(d),month(d),day(d)); d=datetime(2020,3,-1); fprintf('%d-%d-%d\n',year(d),month(d),day(d));")
check S16 "1 10 | 2021-1-1 | 2020-2-1 | 2020-2-29" "$out"
# S17 class(duration([]))
out=$(ev "d=duration([]); fprintf('%s %s\n',class(d),mat2str(size(d)));")
check S17 "duration [0 0]" "$out"
# S18 fscanf size N does not zero-pad at EOF
out=$(ev "fid=fopen('$tmp/vnum.txt','w'); fprintf(fid,'1 2 3 4 5 6\n'); fclose(fid); fid=fopen('$tmp/vnum.txt','r'); A=fscanf(fid,'%d',10); fclose(fid); fprintf('%s\n',mat2str(A'));")
check S18 "[1 2 3 4 5 6]" "$out"
# S20 datevec(0) / datestr(0) year-0 representation
out=$(ev "fprintf('%s | %s\n',mat2str(datevec(0)),datestr(0));")
check S20 "[0 1 0 0 0 0] | 00-Jan-0000 00:00:00" "$out"
# S21 print device extension (+ E34 -djpeg/-dtiff)
out=$(ev "f=figure('Visible','off'); plot(1:2); print('$tmp/vpr','-dpng'); print('$tmp/vprj','-djpeg'); print('$tmp/vprt','-dtiff'); fprintf('%d %d %d %d\n',exist('$tmp/vpr.png','file')>0,exist('$tmp/vpr','file')>0,exist('$tmp/vprj.jpg','file')>0,exist('$tmp/vprt.tif','file')>0); close(f);")
check S21 "1 0 1 1" "$out"

# E01 table string row-name indexing
out=$(ev "T=table([10;20],'RowNames',{'r1','r2'},'VariableNames',{'A'}); fprintf('%d %d %s %d\n',T('r2','A'),T{'r2','A'},mat2str(size(T('r2',:))),T('r2',:).A);")
check E01 "20 20 [1 1] 20" "$out"
# E02 table VariableNames with spaces
out=$(ev "T=table([1;2],[3;4],'VariableNames',{'My Col','2nd'}); fprintf('%s %d\n',strjoin(T.Properties.VariableNames,'|'),T.('My Col')(2));")
check E02 "My Col|2nd 2" "$out"
# E03 cellstr(categorical)
out=$(ev "c=categorical({'a','b'}); x=cellstr(c); fprintf('%s %d %s\n',class(x),numel(x),strjoin(x,','));")
check E03 "cell 2 a,b" "$out"
# E04 strcmp(string array, scalar string) broadcast
out=$(ev "fprintf('%s %s\n',mat2str(strcmp([\"a\" \"b\"],\"a\")),mat2str(strcmp(\"a\",[\"a\" \"b\"])));")
check E04 "[true false] [true false]" "$out"
# E05 strjoin rejects non-character cell elements
out=$(ev "c={1,'a',2.5}; ok=0; try; strjoin(c,','); catch e; ok=1; end; fprintf('%d %s\n',ok,strjoin({'a','b'},','));")
check E05 "1 a,b" "$out"
# E06 strip(str,side) and strip(str,chars,side)
out=$(ev "fprintf('[%s] [%s] [%s] [%s]\n',strip('xxabxx','x','both'),strip('xxabxx','x','left'),strip('  ab  ','right'),strip('xxabxx','x'));")
check E06 "[ab] [abxx] [  ab] [ab]" "$out"
# E17 rmfield/setfield on struct arrays
out=$(ev "s=struct('a',{1,2},'b',{3,4}); t=rmfield(s,'b'); u=setfield(s,{2},'a',9); fprintf('%s %s %d %d %d\n',class(t),mat2str(size(t)),t(2).a,u(1).a,u(2).a);")
check E17 "struct [1 2] 2 1 9" "$out"

# E07 datetime array element indexing in day()
out=$(ev "d=datetime([2020;2021],[1;2],[3;4]); fprintf('%d %d %d %d\n',day(d(1)),day(d(2)),month(d(2)),year(d(2)));")
check E07 "3 4 2 2021" "$out"
# E08 min/max(datetime) ignoring NaT
out=$(ev "d=[datetime(2020,1,2) datetime('NaT') datetime(2020,1,1)]; fprintf('%d %d %d\n',day(min(d)),day(max(d)),isnat(min(d)));")
check E08 "1 2 0" "$out"
# E10 repelem with per-element and per-dimension repeat counts
out=$(ev "fprintf('%s | %s\n',mat2str(repelem([1 2 3],[2 1 3])),mat2str(size(repelem([1 2;3 4],2,1))));")
check E10 "[1 1 2 3 3 3] | [4 2]" "$out"
# E11 unstack with numeric grouping variable
out=$(ev "T=table({'x';'y';'x'},[1;2;3],[4;5;6],'VariableNames',{'G','V','D'}); U=unstack(T,'V','D'); fprintf('%s | %s | %s | %s | %s\n',strjoin(U.Properties.VariableNames,','),strjoin(U.G,','),mat2str(U.D_4),mat2str(U.D_5),mat2str(U.D_6));")
check E11 "G,D_4,D_5,D_6 | x,y | [1;NaN] | [NaN;2] | [3;NaN]" "$out"
# E12 filter2 shape argument
out=$(ev "A=[1 2;3 4]; B=filter2([1 1;1 1],A,'same'); C=filter2([1 1;1 1],A,'full'); D=filter2([1 1;1 1],A,'valid'); fprintf('%s %s %s %s\n',mat2str(size(B)),mat2str(B(:)'),mat2str(size(C)),mat2str(D));")
check E12 "[2 2] [10 7 6 4] [3 3] 10" "$out"
# E13 freqz two outputs
out=$(ev "[H,w]=freqz([1 1],[1 -0.5],4); fprintf('%s %s %g %g\n',mat2str(size(H)),mat2str(size(w)),w(1),w(4));")
check E13 "[1 4] [1 4] 0 3.14159" "$out"

# E14 sort/unique support string and cell arrays
out=$(ev "fprintf('%s | %s | %s\n',strjoin(sort([\"b\" \"a\" \"c\"]),','),strjoin(unique({'b','a','b'}),','),strjoin(unique([\"b\" \"a\" \"b\"]),','));")
check E14 "a,b,c | a,b | a,b" "$out"
# E15 interp1 rejects duplicate sample points
out=$(ev "ok=0; try; y=interp1([1 1 2],[1 2 3],1.5); catch e; ok=1; msg=e.message; end; fprintf('%d %s\n',ok,strtrim(msg));")
check E15 "1 interp1: Sample points must be unique" "$out"
# E16 polyfit warns on rank deficiency and returns minimum-norm coefficients
out=$(ev "warning('off','Adytum:RankDeficient'); p=polyfit([1 1 1],[1 2 3],1); warning('on','Adytum:RankDeficient'); [w,id]=lastwarn; fprintf('%.12g %.12g %s\n',p(1),p(2),id);")
check E16 "1 1 Adytum:RankDeficient" "$out"
# E23 glmfit accepts the 'Constant' option
out=$(ev "x=[1;2;3;4;5]; y=2*x+1; b=glmfit(x,y,'normal','Constant','off'); fprintf('%s\n',mat2str(b',6));")
check E23 "2" "$out"
# E24 ss accepts a fifth argument (sample time Ts)
out=$(ev "sys=ss(0.5,1,1,0,1); [k,L,P]=kalman(sys,1,1); fprintf('%.12g %.12g\n',L,P);")
check E24 "0.265564437075 1.13278221854" "$out"
# E35 script top-level nargin/varargin from `run <file.m> -- args...`
printf "fprintf('n=%%d args=%%s\\\\n', nargin, strjoin(varargin, ','));\n" > "$tmp/args.m"
out=$("$bin_abs" run "$tmp/args.m" -- a b 2>&1)
check E35 "n=2 args=a,b" "$out"
out=$("$bin_abs" run "$tmp/args.m" 2>&1)
check E35e "n=0 args=" "$out"

# E18 save -append merges variables into an existing MAT file
out=$(ev "A=1; save('$tmp/x.mat','A'); B=2; save('$tmp/x.mat','B','-append'); clear A B; load('$tmp/x.mat'); fprintf('%d %d\n',A,B);")
check E18 "1 2" "$out"
# E19 save stores function handles in v7 MAT files
out=$(ev "f=@(x)x; save('$tmp/x.mat','f'); clear f; load('$tmp/x.mat'); fprintf('%s %d\n',func2str(f),f(7));")
check E19 "@(x)x 7" "$out"
# E20 save -v7.3 supports sparse arrays
out=$(ev "sp=sparse(1:5); save('$tmp/x.mat','sp','-v7.3'); clear sp; load('$tmp/x.mat'); fprintf('%s %s\n',mat2str(size(sp)),mat2str(sp));")
check E20 "[1 5] [1 2 3 4 5]" "$out"
# E21 fread src=>dest precision conversion
out=$(ev "fid=fopen('$tmp/i16.bin','w'); fwrite(fid,uint8([1 0 0]),'uint8'); fclose(fid); fid=fopen('$tmp/i16.bin','r'); x=fread(fid,3,'uint8=>uint8'); fclose(fid); fprintf('%s %s\n',class(x),mat2str(x'));")
check E21 "uint8 [1 0 0]" "$out"
# E22 imwrite 2-D grayscale 8-bit BMP
out=$(ev "imwrite(uint8(magic(4)),'$tmp/i3.bmp'); info=imfinfo('$tmp/i3.bmp'); fprintf('%s %s\n',info.Format,info.ColorType);")
check E22 "bmp grayscale" "$out"
# D03 save -ascii uses eight-significant-digit scientific notation
out=$(ev "A=[1 2;3 4]; save('$tmp/vascii.txt','A','-ascii'); fprintf('%s\n',strtrim(fileread('$tmp/vascii.txt')));")
check D03 "1.0000000e+00 2.0000000e+00
3.0000000e+00 4.0000000e+00" "$out"

# E31 bar(Y,'stacked') matrix returns Bar handle
out=$(ev "f=figure; h=bar([1 2;3 4],'stacked'); fprintf('%s %d\n',class(h),ishandle(h)); close(f);")
check E31 "Bar 1" "$out"
# E33 scatter(x,y,S) stores per-point SizeData
out=$(ev "f=figure; h=scatter([1 2],[3 4],[10 20]); fprintf('%s\n',mat2str(get(h,'SizeData'))); close(f);")
check E33 "[10 20]" "$out"

# S12 ordinal(cell) preserves shape as an ordinal object array
out=$(ev "c=ordinal({'lo','mid','hi'}); fprintf('%s %s %d %d\n',class(c),mat2str(size(c)),c(1)<c(2),c(1)<c(3));")
check S12 "ordinal [1 3] 1 0" "$out"
# D02 fprintf without semicolon prints only its output, never `ans = ...`
out=$(ev "fprintf('\\n')" | od -An -tx1 | tr -d ' \n')
check D02 "0a" "$out"
# D05 rowfun default output variable name is Var1
out=$(ev "T=table([1;2;3],[4;5;6],'VariableNames',{'A','B'}); r=rowfun(@(a,b)a+b,T); fprintf('%s\n',strjoin(r.Properties.VariableNames,','));")
check D05 "Var1" "$out"
# D06 `adytum run` rejects a second file instead of silently ignoring it
printf 'disp(1);\n' > "$tmp/d06a.m"
printf 'disp(2);\n' > "$tmp/d06b.m"
out=$("$bin_abs" run "$tmp/d06a.m" "$tmp/d06b.m" 2>&1); rc=$?
case "$out:$rc" in
  *"too many arguments"*:2) check D06 "ok" "ok" ;;
  *) check D06 "ok" "$out (rc=$rc)" ;;
esac
# D07 unknown leading option is reported by name
out=$("$bin_abs" --nosuchopt_xyz eval 'disp(1)' 2>&1); rc=$?
case "$out:$rc" in
  *"unknown option '--nosuchopt_xyz'"*:2) check D07 "ok" "ok" ;;
  *) check D07 "ok" "$out (rc=$rc)" ;;
esac

# D01 classdef disp prints property values next to property names
mkdir -p "$tmp/d01cls"
cat > "$tmp/d01cls/Point.m" <<'EOF'
classdef Point
  properties
    x
    y
  end
  methods
    function obj = Point(x, y)
      if nargin >= 1, obj.x = x; end
      if nargin >= 2, obj.y = y; end
    end
  end
end
EOF
out=$(ev "addpath('$tmp/d01cls'); p=Point(1,2); disp(p);")
check D01 "Point with properties: x: 1 y: 2" "$out"
# D04 graphics handle class names with underlying numeric handle preserved
out=$(ev "f=figure; h=scatter(1:3,4:6); t=tiledlayout(1,2); fprintf('%s %s %s %d %d %d\\n',class(f),class(h),class(t),f,ishandle(f),ishandle(t)); close(f);")
check D04 "matlab.ui.Figure matlab.graphics.chart.primitive.Scatter matlab.graphics.layout.TiledChartLayout 1 1 1" "$out"
# Toolbox round 10: withtol / matfile
out=$(ev "t=withtol(3.14,0.01); fprintf('%g %g %d\\n',t.Value,t.Tol,exist('withtol'));")
check T10_WITHTOL "3.14 0.01 2" "$out"
out=$(ev "m=matfile('$tmp/t10.mat'); matfile_write(m,'x',42); matfile_write(m,'y',7); n=matfile_read(m,'x'); k=matfile_read(m,'y'); fprintf('%s %d %d\\n',m.Properties.Source,n,k);")
check T10_MATFILE "$tmp/t10.mat 42 7" "$out"
# Toolbox round 11: ellip (Cauer) and h5read/h5write
out=$(ev "[b,a]=ellip(4,1,20,0.4); fprintf('%.4f %.4f %d %d %d\\n',b(1),a(2),numel(b),numel(a),a(1));")
check T11_ELLIP_LP "0.1753 -1.3127 5 5 1" "$out"
out=$(ev "[bh,ah]=ellip(4,1,20,0.6,'high'); [bp,ap]=ellip(3,1,30,[0.3,0.6],'bandpass'); [bs,as]=ellip(3,1,30,[0.3,0.6],'bandstop'); fprintf('%d %d %d %d %d %d %d\\n',numel(bh),numel(ah),numel(bp),numel(ap),numel(bs),numel(as),max(abs(roots(ah)))<1 && max(abs(roots(ap)))<1 && max(abs(roots(as)))<1);")
check T11_ELLIP_TYPES "5 5 7 7 7 7 1" "$out"
out=$(ev "f='$tmp/t11.h5'; h5write(f,'/x',[1 2 3;4 5 6]); h5write(f,'y',int32([7;8])); h5write(f,'flag',[true false true]); h5write(f,'txt','hello'); h5write(f,'/x',[9 8]); d=h5read(f,'x'); fprintf('%g %g %d %d %d %s\\n',d(1),d(2),h5read(f,'y')(2),islogical(h5read(f,'flag')),numel(h5read(f,'txt')),h5read(f,'txt'));")
check T11_H5_RT "9 8 8 1 5 hello" "$out"
out=$(ev "f='$tmp/t11.h5'; ids={}; try, h5read(f,'/missing'); catch e, ids{1}=e.identifier; end; try, h5read('$tmp/no_such.h5','x'); catch e, ids{2}=e.identifier; end; fprintf('%s %s\\n',ids{1},ids{2});")
check T11_H5_ERR "Adytum:UndefinedVariable Adytum:InvalidFileId" "$out"

# Toolbox round 12: implay + VideoReader (bounded synthetic GIF / RGB24 AVI)
python3 - "$tmp" <<'PY'
import struct, sys, pathlib
out = pathlib.Path(sys.argv[1])
# 2x2 2-frame GIF89a (100 ms per frame: red, green).
gif = bytes.fromhex(
    '47494638396102000200810000ff0000000000000000000000'
    '21ff0b4e45545343415045322e300301000000'
    '21f904000a0000002c000000000200020000080600010804101000'
    '21f904010a0001002c00000000020002008100ff00000000000000000000'
    '0806000108041010003b'
)
(out / 't12.gif').write_bytes(gif)
def chunk(fourcc, payload):
    return fourcc + struct.pack('<I', len(payload)) + payload + (b'\x00' if len(payload) % 2 else b'')
W, H = 2, 2
stride = ((W * 3 + 3) // 4) * 4
def frame(colour):
    row = bytes(colour) * W
    return (row + b'\x00' * (stride - len(row))) * H
avih = struct.pack('<IIIIIIIIIIIIII', 50000, 0, 0, 0x10, 2, 0, 1, stride * H, W, H, 0, 0, 0, 0)
avih += b'\x00' * (56 - len(avih))
strh = struct.pack('<4s4sIHHIIIIIIIIhhhh', b'vids', b'DIB ', 0, 0, 0, 1, 20, 0, 2, stride * H, 0, 0, 0, 0, 0, 0, 0)
strf = struct.pack('<IiiHHIIiiII', 40, W, H, 1, 24, 0, stride * H, 0, 0, 0, 0)
hdrl = b'hdrl' + chunk(b'avih', avih) + chunk(b'LIST', b'strl' + chunk(b'strh', strh) + chunk(b'strf', strf))
movi = b'movi' + chunk(b'00db', frame((255, 0, 0))) + chunk(b'00db', frame((0, 255, 0)))
body = b'AVI ' + chunk(b'LIST', hdrl) + chunk(b'LIST', movi)
(out / 't12.avi').write_bytes(b'RIFF' + struct.pack('<I', len(body)) + body)
(out / 't12.mp4').write_bytes(b'not a video')
PY
out=$(ev "h=implay(ones(4,4,3,3),24); f=h.step(); n=h.play(); h.close(); fprintf('%d %g %d %d %d %d %d %d\\n',h.FrameCount,h.FrameRate,h.CurrentFrame,size(f,1),size(f,2),size(f,3),n,h.IsOpen);")
check T12_IMPLAY "3 24 4 4 4 3 2 0" "$out"
out=$(ev "ids={}; try, implay('bad'); catch e, ids{1}=e.identifier; end; try, implay(ones(4,4),-1); catch e, ids{2}=e.identifier; end; fprintf('%s %s\\n',ids{1},ids{2});")
check T12_IMPLAY_ERR "Adytum:InvalidArgument Adytum:InvalidArgument" "$out"
out=$(ev "g=VideoReader('$tmp/t12.gif'); a=videoReader('$tmp/t12.avi'); fg=read(g,1); fa=read(a,2); fs=read(g); fprintf('%d %d %d %g %g %d %d %g %g %d %d %d %d %d %d %d\\n',g.Width,g.Height,g.NumberOfFrames,g.FrameRate,g.Duration,hasFrame(g),a.NumberOfFrames,a.FrameRate,a.Duration,size(fg,3),double(fg(1,1,1)),double(fa(1,1,2)),double(fs(1,1,1)),strcmp(getfile(g),'$tmp/t12.gif'),strcmp(g.Name,'t12.gif'),hasFrame(g));")
check T12_VIDEO "2 2 2 10 0.2 1 2 20 0.1 3 255 255 255 1 1 1" "$out"
out=$(ev "try, VideoReader('$tmp/t12.mp4'); fprintf('NOERR\\n'); catch e, fprintf('%s\\n',e.identifier); end;")
check T12_VIDEO_ERR "Adytum:InvalidFileId" "$out"
out=$(ev "c=onCleanup(@() fprintf('clear-ran')); clear c;")
check T14_CLEANUP_CLEAR "clear-ran" "$out"
out=$(ev "c=onCleanup(@() fprintf('del-ran')); delete(c); delete(c);")
check T14_CLEANUP_DELETE "del-ran" "$out"
out=$(ev "t=timer('TasksToExecute',2,'StartFcn',@() fprintf('s '),'TimerFcn',@() fprintf('t '),'StopFcn',@() fprintf('e ')); start(t); fprintf('%d %d\\n',t.TasksExecuted,t.Running);")
check T14_TIMER_ORDER "s t t e 2 0" "$out"
out=$(ev "t=timer('TimerFcn',@() error('X:e','bad')); try, start(t); catch err, fprintf('%s %d %d\\n',err.identifier,t.TasksExecuted,t.Running); end")
check T14_TIMER_ERR "Adytum:CallbackError 0 0" "$out"

# S23 webread/websave/urlread/urlwrite and xmlread/xmlwrite (§1.4)
printf 'hello r9 web\n' > "$tmp/wr.txt"
printf '{"k":7,"name":"orion"}' > "$tmp/wr.json"
printf '<root a="1"><item>hi</item><empty/></root>' > "$tmp/wr.xml"
out=$(ev "s=webread('file://$tmp/wr.txt'); j=webread('file://$tmp/wr.json'); [r,st]=urlread('file://$tmp/wr.txt'); fprintf('%s|%s|%d|%s|%d\n',strtrim(s),j.name,j.k,strtrim(r),st);")
check S23_WEBREAD "hello r9 web|orion|7|hello r9 web|1" "$out"
out=$(ev "p=websave('$tmp/wr_saved.txt','file://$tmp/wr.txt'); [q,st]=urlwrite('file://$tmp/wr.txt','$tmp/wr_saved2.txt'); fprintf('%d %d %d %d %d\n',strcmp(p,'$tmp/wr_saved.txt'),strcmp(fileread(p),fileread('$tmp/wr.txt')),strcmp(fileread('$tmp/wr_saved2.txt'),fileread('$tmp/wr.txt')),strcmp(q,'$tmp/wr_saved2.txt'),st);")
check S23_WEBSAVE "1 1 1 1 1" "$out"
out=$(ev "d=xmlread('$tmp/wr.xml'); x=xmlwrite(d); d2=xmlread(x); fprintf('%s %s %s %d %d %s %d\n',d.Name,d.Attributes.a,d.Children(1).Name,numel(d.Children),numel(d.Children(2).Children),d2.Children(1).Text,strcmp(xmlwrite(d2),x));")
check S23_XMLROUND "root 1 item 2 0 hi 1" "$out"
out=$(ev "ids={}; try, webread('ftp://example.invalid/x'); catch e, ids{1}=e.identifier; end; try, webread('file://$tmp/no_such_webread_file'); catch e, ids{2}=e.identifier; end; try, urlread('ftp://example.invalid/x'); catch e, ids{3}=e.identifier; end; fprintf('%s %s %s\n',ids{1},ids{2},ids{3});")
check S23_WEBERR "Adytum:InvalidArgument Adytum:Runtime Adytum:InvalidArgument" "$out"
out=$(ev "ids={}; try, xmlread('<root><a></root>'); catch e, ids{1}=e.identifier; end; try, xmlread('$tmp/no_such_xml_file.xml'); catch e, ids{2}=e.identifier; end; try, xmlwrite('<bad'); catch e, ids{3}=e.identifier; end; fprintf('%s %s %s\n',ids{1},ids{2},ids{3});")
check S23_XMLERR "Adytum:InvalidArgument Adytum:InvalidFileId Adytum:InvalidArgument" "$out"

echo "r9_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
