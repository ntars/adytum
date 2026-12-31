function Y = mapminmax(X, ymin, ymax)
% MAPMINMAX  Scale values to [ymin, ymax] (default [-1, 1]).
if nargin < 2 || isempty(ymin), ymin = -1; end
if nargin < 3 || isempty(ymax), ymax = 1; end
lo = min(X(:)); hi = max(X(:));
if hi == lo
    Y = (ymin + ymax) / 2 * ones(size(X));
else
    Y = (X - lo) / (hi - lo) * (ymax - ymin) + ymin;
end
end
