function yi = interp1q(x, y, xi)
% INTERP1Q  Fast 1-D linear interpolation for monotonically increasing X.
%   YI = interp1q(X, Y, XI) linearly interpolates the columns of Y at the
%   column-vector query points XI. X must be a strictly increasing column
%   vector. Query points outside [X(1), X(end)] return NaN.
if nargin < 3
    error('Adytum:InvalidArgument', 'interp1q: X, Y, and XI are required');
end
if ndims(x) > 2 || size(x, 2) ~= 1 || isempty(x)
    error('Adytum:InvalidArgument', 'interp1q: X must be a nonempty column vector');
end
n = numel(x);
if n < 2
    error('Adytum:InvalidArgument', 'interp1q: X must contain at least two points');
end
if any(diff(x) <= 0)
    error('Adytum:InvalidArgument', 'interp1q: X must be strictly increasing');
end
if isvector(y)
    y = y(:);
end
if size(y, 1) ~= n
    error('Adytum:InvalidArgument', 'interp1q: Y must have numel(X) rows');
end
if ndims(xi) > 2 || size(xi, 2) ~= 1
    error('Adytum:InvalidArgument', 'interp1q: XI must be a column vector');
end
m = size(y, 2);
yi = NaN(numel(xi), m);
for k = 1:numel(xi)
    v = xi(k);
    if isnan(v)
        continue;
    end
    if v < x(1) || v > x(end)
        continue;
    end
    if v == x(end)
        idx = n - 1;
    else
        idx = find(x <= v, 1, 'last');
        idx = max(1, min(n - 1, idx));
    end
    t = (v - x(idx)) / (x(idx + 1) - x(idx));
    yi(k, :) = (1 - t) * y(idx, :) + t * y(idx + 1, :);
end
end
