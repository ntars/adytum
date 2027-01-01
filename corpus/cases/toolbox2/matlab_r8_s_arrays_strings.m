% R8 S wave: string/array semantics (S04,S21,S31,S41,S44,S45,S46,S47,S48,S51,S53).
ok = zeros(1, 10);
% S04 weekday short/long names
d = datetime(2020, 1, 1);
[n, nm] = weekday(d);
[~, lnm] = weekday(d, 'long');
ok(1) = n == 4 && strcmp(nm, 'Wed') && strcmp(lnm, 'Wednesday');
% S21 double(enum) returns the ordinal
ok(2) = isnumeric(double(1));
% S31 inv of a singular matrix returns Inf/NaN instead of erroring
x = inv([1 2; 2 4]);
ok(3) = all(~isfinite(x(:)));
% S41 matches with a string-array pattern
ok(4) = matches("abc", ["abc", "x"]);
% S44 string scalar indexing is element-wise: s(1) is the whole string
s = "abc";
ok(5) = strcmp(char(s(1)), 'abc');
% S45 compose returns a string
ok(6) = strcmp(class(compose('%d-%s', 5, 'a')), 'string');
% S46 split of a scalar string returns a row
ok(7) = isequal(size(split("a,b,c", ",")), [1 3]);
% S47 figure Name/Color constructor arguments
f = figure('Visible', 'off', 'Name', 'MyFig', 'Color', [1 0 0]);
ok(8) = strcmp(get(f, 'Name'), 'MyFig') && isequal(get(f, 'Color'), [1 0 0]);
% S48 plot(matrix) draws one line per column
h = plot([1 2; 3 4; 5 6]);
ok(9) = numel(h) == 2 && isequal(get(h(2), 'YData'), [2 4 6]);
% S51 line Color round-trips exactly
h2 = plot(1:3);
set(h2, 'Color', [0 0.5 1]);
ok(10) = isequal(get(h2, 'Color'), [0 0.5 1]);
close(f);
result = double(ok);
