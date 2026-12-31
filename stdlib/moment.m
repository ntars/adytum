function m = moment(x, k, dim)
% MOMENT  Central moment of order k (default k = 2).
% m = moment(x) returns the second central moment; m = moment(x, k)
% computes mean((x - mean(x)).^k) along the first non-singleton dimension.
% m = moment(x, k, dim) operates along dimension dim.
if nargin < 2 || isempty(k)
    k = 2;
end
if k < 0 || k ~= fix(k)
    error('Adytum:InvalidArgument', 'moment: k must be a nonnegative integer');
end
xd = double(x);
if nargin < 3 || isempty(dim)
    if isvector(xd)
        v = xd(:);
        m = mean((v - mean(v)).^k);
        return;
    end
    dim = 1;
end
if dim == 1
    c = size(xd, 2);
    m = zeros(1, c);
    for j = 1:c
        col = xd(:, j);
        m(j) = mean((col - mean(col)).^k);
    end
elseif dim == 2
    r = size(xd, 1);
    m = zeros(r, 1);
    for i = 1:r
        row = xd(i, :);
        m(i) = mean((row - mean(row)).^k);
    end
else
    error('Adytum:InvalidArgument', 'moment: dim must be 1 or 2');
end
end
