function y = quantile(x, p)
% QUANTILE  Quantiles along the first non-singleton dimension (columns for matrices).
%   y = quantile(x)      median (p = 0.5).
%   y = quantile(x, p)   quantile(s) at probability p (0 <= p <= 1).
if nargin < 2
    p = 0.5;
end
if isvector(x)
    y = quantile_vec(x(:), p);
    y = reshape(y, size(p));
    return;
end
[m, n] = size(x);
ps = p(:);
np = numel(ps);
out = zeros(np, n);
for j = 1:n
    out(:, j) = quantile_vec(x(:, j), ps);
end
y = out;
end

function y = quantile_vec(x, p)
x = sort(x(:));
n = numel(x);
ps = p(:);
if n == 0
    y = NaN * ones(size(ps));
    return;
elseif n == 1
    y = x(1) * ones(size(ps));
    return;
end
pos = 1 + (n - 1) * ps;
lo = floor(pos);
hi = ceil(pos);
frac = pos - lo;
lo = max(1, min(n, lo));
hi = max(1, min(n, hi));
y = (1 - frac) .* x(lo) + frac .* x(hi);
end
