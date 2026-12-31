% R5 E wave 1: language/OOP/handles/containers (E01-E09, E34).
classdef (Sealed) R5ELang
  properties
    x = 1
  end
end
classdef (Sealed) R5ELangBase
end
classdef R5ELangSub < R5ELangBase
end
classdef R5EHandle < handle
  properties
    v = 1
  end
end
classdef R5EAbs
  methods (Abstract)
    area(obj)
  end
end
s = R5ELang();
ok1 = s.x == 1;
a = R5EHandle();
b = a;
ok2 = (a == b);
f1 = @sin;
f2 = @sin;
ok3 = (f1 == f2);
fig = figure('Visible', 'off');
plot(1:2);
subplot(2, 2, 1); plot(1:2); a1 = gca();
subplot(2, 2, 2); plot(2:3); a2 = gca();
ok4 = (a1 ~= a2) && (gca() == gca());
close(fig);
r = cellfun(@(v) error('X:y', 'bad'), {1, 2}, 'ErrorHandler', @(e, v) -1);
ok5 = isequal(r, [-1 -1]);
fn = functions(@sin);
ok6 = isstruct(fn) && strcmp(fn.function, 'sin') && exist('functions') == 5;
ok7 = strcmp(mfilename(), 'matlab_r5_e_lang');
r1 = regexprep({'a1', 'b2'}, '\d', '#');
ok8 = iscell(r1) && strcmp(r1{1}, 'a#') && strcmp(r1{2}, 'b#');
t1 = strtrim({' a ', ' b '});
ok9 = iscell(t1) && strcmp(t1{1}, 'a') && strcmp(t1{2}, 'b');
cn = contains({'abc', 'xyz'}, 'y');
ok10 = cn(1) == 0 && cn(2) == 1;
rp = replace({'ab', 'cb'}, 'b', 'X');
ok11 = iscell(rp) && strcmp(rp{1}, 'aX') && strcmp(rp{2}, 'cX');
sj = strjoin(["a" "b"], '-');
ok12 = isstring(sj) && strcmp(char(sj), 'a-b');
sd = str2double({'1', '2'});
ok13 = isa(sd, 'double') && sd(1) == 1 && sd(2) == 2;
sp1 = strsplit('a,b;c', {',', ';'});
sp2 = strsplit('a1b2c', '\d', 'DelimiterType', 'regularexpression');
ok14 = numel(sp1) == 3 && numel(sp2) == 3 && strcmp(sp2{2}, 'b');
Aq = [1 2; 3 4; 5 6];
[Q, R, p] = qr(Aq, 'vector');
ok15 = strcmp(class(p), 'double') && numel(p) == 2 && norm(Aq(:, p) - Q * R) < 1e-9;
ac1 = accumarray([1; 1; 2], [3; 4; 5], [3 1], @max);
ac2 = accumarray([1 1; 2 2], [1; 2], [2 2]);
ok16 = isequal(ac1, [4; 5; 0]) && isequal(ac2, [1 0; 0 2]);
caught = false;
try
  z = R5ELangSub();
catch
  caught = true;
end
ok17 = caught;
caught2 = false;
try
  z2 = R5EAbs();
catch
  caught2 = true;
end
ok18 = caught2;
result = [ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18];
