% R4 S-wave part 2: S22-S34 (whos, duration/calendar vectors, categorical, table IO, graphics, linalg).
A = 1; B = 2; w = whos();
ok1 = numel(w) >= 2;
save('/tmp/r4_s2_data.mat', 'A');
wf = whos('-file', '/tmp/r4_s2_data.mat');
ok2 = numel(wf) == 1 && strcmp(wf(1).name, 'A');
h = hours(0:3);
ok3 = strcmp(class(h), 'duration') && numel(h) == 4;
v = hours(1) + hours(0:3);
ok4 = strcmp(class(v), 'duration') && numel(v) == 4 && v(1).Seconds == 3600 && v(4).Seconds == 14400;
cd = caldays(0:3);
dt = datetime(2020, 1, 1) + caldays(0:3);
ok5 = strcmp(class(cd), 'calendarDuration') && numel(cd) == 4 && numel(dt) == 4 && dt(4).Day == 4;
cm = calmonths(1:3);
ok6 = strcmp(class(cm), 'calendarDuration') && numel(cm) == 3;
c = categorical({'b', 'a', 'b'});
cats = categories(c);
ok7 = numel(c) == 3 && strcmp(cats{1}, 'a') && strcmp(cats{2}, 'b');
c2 = c(2);
ok8 = strcmp(class(c2), 'categorical') && numel(c2) == 1;
c3 = categorical({'a', 'b'}, {'b', 'a'});
ok9 = strcmp(c3.Categories{1}, 'b') && strcmp(c3.Categories{2}, 'a');
c4 = categorical({'a', 'b'}, 'Ordinal', true);
ok10 = logical(c4.Ordinal);
T = table([1; 2], {'a'; 'b'}, 'VariableNames', {'ID', 'Name'});
T2 = addvars(T, [7; 8], 'NewName', 'Extra');
ok11 = strcmp(strjoin(T2.Properties.VariableNames, ','), 'ID,Name,Extra');
T3 = addvars(T, [7; 8], 'Extra', 'Before', 'ID');
ok12 = strcmp(strjoin(T3.Properties.VariableNames, ','), 'Extra,ID,Name');
T4 = addvars(T, [7; 8], 'Extra', 'After', 1);
ok13 = strcmp(strjoin(T4.Properties.VariableNames, ','), 'ID,Extra,Name');
fid = fopen('/tmp/r4_head.csv', 'w'); fprintf(fid, 'A,B\n1,2\n3,4\n'); fclose(fid);
M = readmatrix('/tmp/r4_head.csv');
ok14 = size(M, 1) == 2 && size(M, 2) == 2 && M(1, 1) == 1;
fid = fopen('/tmp/r4_num.csv', 'w'); fprintf(fid, '1,2\n3,4\n5,6\n'); fclose(fid);
M1 = readmatrix('/tmp/r4_num.csv', 'NumHeaderLines', 1);
M2 = readmatrix('/tmp/r4_num.csv', 'Range', [2 1 3 2]);
ok15 = size(M1, 1) == 2 && size(M1, 2) == 2 && size(M2, 1) == 2 && size(M2, 2) == 2 && M2(1, 1) == 3;
T5 = table([1; 2], {'a'; 'b'}, 'VariableNames', {'ID', 'Name'});
writetable(T5, '/tmp/r4_book.xlsx');
fid = fopen('/tmp/r4_book.xlsx', 'r'); magic = fread(fid, 4, 'uint8'); fclose(fid);
ok16 = magic(1) == 80 && magic(2) == 75 && magic(3) == 3 && magic(4) == 4;
ok17 = false;
try
  MX = readmatrix('/tmp/r4_book.xlsx');
  ok17 = size(MX, 1) == 2 && size(MX, 2) == 1 && MX(1, 1) == 1 && MX(2, 1) == 2;
catch
  ok17 = false;
end
f = figure('Visible', 'off');
hp = plot(1:3);
lg = legend('a');
xl = xlim(); yl = ylim();
gx = get(gca, 'XLim');
ok18 = numel(hp) > 0 && numel(lg) > 0 && numel(xl) == 2 && numel(yl) == 2 && numel(gx) == 2 && xl(1) == 1 && xl(2) == 3;
close(f);
ok19 = nargout(@r4_two) == 2 && nargin(@r4_two) == 1;
ok20 = nargout('r4_vf') == -1 && nargin('r4_vf') == -1;
ok21 = nargin(@sin) == 1 && nargin('sin') == 1 && nargout('size') == 2;
[Q0, R0] = qr([1 2; 3 4; 5 6], 0);
[Qe, Re] = qr([1 2; 3 4; 5 6], 'econ');
ok22 = size(Q0, 1) == 3 && size(Q0, 2) == 2 && size(R0, 1) == 2 && size(R0, 2) == 2 && size(Re, 1) == 2 && size(Re, 2) == 2 && size(Qe, 2) == 2;
A2 = [4 2; 2 3];
L = chol(A2, 'lower');
ok23 = ~isequal(L, chol(A2)) && norm(L * L' - A2) < 1e-12;
[Qp, Rp, Pp] = qr([1 2; 3 4; 5 6]);
ok24 = size(Pp, 1) == 2 && size(Pp, 2) == 2 && norm([1 2; 3 4; 5 6] * Pp - Qp * Rp) < 1e-10;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24]);

function [a, b] = r4_two(x)
  a = x; b = x + 1;
end
function varargout = r4_vf(varargin)
  varargout = {1};
end
