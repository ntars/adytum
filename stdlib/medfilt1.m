function y = medfilt1(x, n)
% MEDFILT1  1-D median filter with window n (default 3).
%   Out-of-range samples are zero-padded (MATLAB semantics) and the input
%   orientation (row/column) is preserved.
if nargin < 2
    n = 3;
end
was_row = size(x, 1) == 1 && size(x, 2) > 1;
x = x(:);
m = numel(x);
y = zeros(m, 1);
half = floor(n / 2);
for i = 1:m
    lo = i - half;
    hi = i + half;
    w = zeros(1, hi - lo + 1);
    for k = lo:hi
        if k >= 1 && k <= m
            w(k - lo + 1) = x(k);
        else
            w(k - lo + 1) = 0;
        end
    end
    y(i) = median(w);
end
if was_row
    y = y';
end
end
