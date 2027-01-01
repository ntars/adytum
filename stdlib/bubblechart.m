function h = bubblechart(x, y, sz, c)
% BUBBLECHART  Bubble chart (headless scatter with size/color data).
%   H = BUBBLECHART(X, Y, SZ) draws a scatter plot of X and Y and returns a
%   struct handle with Type 'bubblechart', XData, YData, SizeData, CData and
%   Figure.  SZ is a scalar (broadcast) or vector of nonnegative bubble sizes.
%   H = BUBBLECHART(X, Y, SZ, C) also stores color data C: a color name,
%   an RGB triplet, an N-by-3 RGB matrix or an N-element value vector.
if nargin < 3
    error('Adytum:InvalidArgument', 'bubblechart: requires x, y and sz');
end
if ~(isnumeric(x) || islogical(x)) || ~isvector(x) || isempty(x)
    error('Adytum:InvalidArgument', 'bubblechart: x must be a nonempty numeric vector');
end
if ~(isnumeric(y) || islogical(y)) || ~isvector(y) || numel(y) ~= numel(x)
    error('Adytum:InvalidArgument', 'bubblechart: y must match x in length');
end
if ~(isnumeric(sz) || islogical(sz)) || isempty(sz)
    error('Adytum:InvalidArgument', 'bubblechart: sz must be numeric');
end
xv = double(x(:).');
yv = double(y(:).');
n = numel(xv);
if any(~isfinite(xv)) || any(~isfinite(yv))
    error('Adytum:InvalidArgument', 'bubblechart: x and y must be finite');
end
if numel(sz) == 1
    szv = double(sz) * ones(1, n);
else
    if ~isvector(sz) || numel(sz) ~= n
        error('Adytum:InvalidArgument', 'bubblechart: sz must be a scalar or match x in length');
    end
    szv = double(sz(:).');
end
if any(~isfinite(szv)) || any(szv < 0)
    error('Adytum:InvalidArgument', 'bubblechart: sz must be finite and nonnegative');
end
cdata = [];
if nargin >= 4 && ~isempty(c)
    if ischar(c) || isstring(c)
        cdata = char(c);
    elseif isnumeric(c) || islogical(c)
        if size(c, 1) == n && size(c, 2) == 3
            cdata = double(c);
        elseif numel(c) == n
            cdata = double(c(:).');
        elseif numel(c) == 3
            cdata = double(c(:).');
        else
            error('Adytum:InvalidArgument', 'bubblechart: color data must match x in length');
        end
        if any(~isfinite(cdata(:)))
            error('Adytum:InvalidArgument', 'bubblechart: color data must be finite');
        end
    else
        error('Adytum:InvalidArgument', 'bubblechart: invalid color data');
    end
end
scatter(xv, yv);
fig = gcf;
h = struct('Type', 'bubblechart', 'XData', xv, 'YData', yv, ...
    'SizeData', szv, 'CData', cdata, 'Figure', fig);
end
