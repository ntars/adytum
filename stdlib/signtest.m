function p = signtest(x, y)
% SIGNTEST  Two-sided sign test p-value.
x = x(:); y = y(:);
d = x - y;
d = d(d ~= 0);
n = numel(d);
if n == 0
    p = 1;
    return;
end
pos = sum(d > 0);
neg = n - pos;
k = min(pos, neg);
p = 2 * binocdf(k, n, 0.5);
if p > 1, p = 1; end
end
