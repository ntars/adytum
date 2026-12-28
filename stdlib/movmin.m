function y = movmin(x, k)
% MOVMIN  Centered moving minimum.
if nargin < 2
    k = 3;
end
x = x(:);
n = numel(x);
h = floor(k / 2);
y = zeros(n, 1);
for i = 1:n
    lo = max(1, i - h);
    hi = min(n, i + h);
    w = x(lo:hi);
    y(i) = min(w);
end
end
