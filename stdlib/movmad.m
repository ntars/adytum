function y = movmad(x, k)
% MOVMAD  Moving median absolute deviation.
x = x(:);
if nargin < 2 || isempty(k), k = 3; end
n = numel(x);
y = zeros(size(x));
half = floor(k / 2);
for i = 1:n
    lo = max(1, i - half);
    hi = min(n, i + half);
    w = x(lo:hi);
    m = median(w);
    y(i) = median(abs(w - m));
end
end
