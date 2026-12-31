function BW = poly2mask(x, y, m, n)
% POLY2MASK  Convert a polygon to a region-of-interest mask.
% BW = poly2mask(x, y, m, n) sets pixels whose centers lie inside the
% closed polygon with vertices (x, y) to true in an m-by-n mask.
if nargin < 4
    error('Adytum:InvalidArgument', 'poly2mask: expected x, y, m, n');
end
x = double(x(:));
y = double(y(:));
if numel(x) ~= numel(y)
    error('Adytum:InvalidArgument', 'poly2mask: x and y must have the same length');
end
if m < 1 || n < 1 || m ~= fix(m) || n ~= fix(n)
    error('Adytum:InvalidArgument', 'poly2mask: m and n must be positive integers');
end
BW = false(m, n);
k = numel(x);
if k < 3
    return;
end
for r = 1:m
    py = r;
    for c = 1:n
        px = c;
        inside = false;
        j = k;
        for i = 1:k
            xi = x(i); yi = y(i);
            xj = x(j); yj = y(j);
            if (yi > py) ~= (yj > py)
                xint = xi + (py - yi) * (xj - xi) / (yj - yi);
                if px < xint
                    inside = ~inside;
                end
            end
            j = i;
        end
        BW(r, c) = inside;
    end
end
end
