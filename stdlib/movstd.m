function y = movstd(x, k)
% MOVSTD  Centered moving standard deviation (n-1).
if nargin < 2
    k = 3;
end
was_row = isrow(x);
x = x(:);
n = numel(x);
h = floor(k / 2);
y = zeros(n, 1);
for i = 1:n
    lo = max(1, i - h);
    hi = min(n, i + h);
    w = x(lo:hi);
    y(i) = sqrt(var(w));
end
if was_row
    y = y';
end
end
