function y = medfilt1(x, n)
% MEDFILT1  1-D median filter with window n (default 3).
if nargin < 2
    n = 3;
end
x = x(:);
m = numel(x);
y = zeros(m, 1);
half = floor(n / 2);
for i = 1:m
    lo = max(1, i - half);
    hi = min(m, i + half);
    y(i) = median(x(lo:hi));
end
end
