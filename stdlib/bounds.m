function [lo, hi] = bounds(x, dim)
% BOUNDS  Minimum and maximum along the first non-singleton dimension.
if nargin < 2 || isempty(dim)
    sz = size(x);
    dim = 1;
    for k = 1:numel(sz)
        if sz(k) ~= 1
            dim = k;
            break;
        end
    end
end
lo = min(x, [], dim);
hi = max(x, [], dim);
if nargout <= 1
    if isvector(x) && nargin < 2
        lo = [lo, hi];
    else
        lo = [lo, hi];
    end
end
end
