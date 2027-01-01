% R8 E wave language/table/linalg (E02,E03,E06,E09,E10,E11,E12,E13,E14,E15).
ok = zeros(1, 10);
% E02 table brace assignment
T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'});
T{1, 1} = 7;
ok(1) = T{1, 1} == 7;
% E03 dateshift calendar / next / previous
t = datetime('2020-02-29');
ok(2) = day(dateshift(t, 'calendar')) == 29 && day(dateshift(t, 'next', 'day')) == 1;
% E06 cellfun with non-scalar output and default UniformOutput errors
e6 = false;
try
  cellfun(@(x) [x x], {1, 2});
catch
  e6 = true;
end
ok(3) = e6;
% E09 call on a brace-indexed function handle
f = @(x) x + 1;
c = {f};
ok(4) = c{1}(5) == 6;
% E10 rmfield with a cellstr of names
s = rmfield(struct('a', 1, 'b', 2, 'c', 3), {'a', 'c'});
ok(5) = numel(fieldnames(s)) == 1;
% E11 struct2cell on a struct array
ok(6) = iscell(struct2cell(struct('a', {1, 2})));
% E12 setxor with cellstr inputs
r = setxor({'a', 'b'}, {'b', 'c'});
ok(7) = numel(r) == 2;
% E13 [R,p]=chol of a non-positive-definite matrix
[R, p] = chol([1 2; 2 1]);
ok(8) = p == 2 && isequal(R, 1);
% E14 matches IgnoreCase option
ok(9) = matches('ABC', 'abc', 'IgnoreCase', true);
% E15 strip with a side argument
ok(10) = strcmp(strip('  hi  ', 'left'), 'hi  ');
result = double(ok);
