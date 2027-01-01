function y = movmax(x, k)
% MOVMAX  Centered moving max.
if nargin < 2
    k = 3;
end
if isvector(x)
    y = reshape(movmax_vec(x(:), k), size(x));
else
    y = zeros(size(x));
    for c = 1:size(x, 2)
        y(:, c) = movmax_vec(x(:, c), k);
    end
end
end

function y = movmax_vec(x, k)
n = numel(x);
h = floor(k / 2);
y = zeros(n, 1);
for i = 1:n
    lo = max(1, i - h);
    hi = min(n, i + h);
    w = x(lo:hi);
    y(i) = max(w);
end
end
