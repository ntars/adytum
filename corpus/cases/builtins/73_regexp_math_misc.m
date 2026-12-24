% Self-authored case: regexp/regexprep, bsxfun, erf/gammaln, ind2sub/sub2ind, diag offset.
s = regexprep('a1b2c3', '[0-9]', '#');
parts = regexp('x-y-z', '-', 'split');
m = regexp('ab12cd34', '[0-9]+', 'match');
t = regexp('hello world', '\w+', 'match');
b1 = bsxfun(@plus, [1;2], [10 20]);
b2 = bsxfun(@times, [1 2 3], [2;3]);
e1 = erf(1);
e2 = erfc(1);
g1 = gammaln(5);
nr = nthroot(27, 3);
idv = idivide(7, 2);
fac = factor(12);
d1 = diag([1 2 3], 1);
[i1, j1] = ind2sub([2 3], 4);
l1 = sub2ind([2 3], 2, 2);
platform_ok = (isunix() + ispc()) >= 1;
result = [strcmp(s, 'a#b#c#'), numel(parts) == 3, strcmp(parts{2}, 'y'), ...
          numel(m) == 2, strcmp(m{1}, '12'), numel(t) == 2, ...
          b1(1,1) == 11, b1(2,2) == 22, b2(2,3) == 9, ...
          abs(e1 - 0.8427007929) < 1e-6, abs(e2 - 0.1572992071) < 1e-6, ...
          abs(g1 - 3.1780538303) < 1e-6, nr == 3, idv == 3, ...
          numel(fac) == 3 && fac(1) == 2 && fac(3) == 3, ...
          size(d1, 1) == 4 && d1(2, 1) == 1 && d1(4, 3) == 3, ...
          i1 == 2 && j1 == 2, l1 == 4, platform_ok];
