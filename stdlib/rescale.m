function y = rescale(x, lo, hi)
% RESCALE  Map values of x linearly into [lo, hi] (default [0, 1]).
if nargin < 2, lo = 0; end
if nargin < 3, hi = 1; end
mn = min(x(:));
mx = max(x(:));
if mx == mn
    y = zeros(size(x)) + lo;
else
    y = (x - mn) ./ (mx - mn) .* (hi - lo) + lo;
end
end
