function y = movfun(f, x, k)
% MOVFUN  Apply f to a moving window of length k.
x = x(:);
if nargin < 3 || isempty(k), k = 3; end
n = numel(x);
y = zeros(size(x));
half = floor(k / 2);
for i = 1:n
    lo = max(1, i - half);
    hi = min(n, i + half);
    y(i) = f(x(lo:hi));
end
end
