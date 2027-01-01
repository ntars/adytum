function y = quantile(x, p, varargin)
% QUANTILE  Quantiles along a dimension (MATLAB default plotting-position).
%   y = quantile(x)            median
%   y = quantile(x, p)         quantile(s) at probability p
%   y = quantile(x, p, dim)    quantiles along dimension dim
%   y = quantile(..., 'Method', 'exact'|'approximate')
if nargin < 2 || isempty(p), p = 0.5; end
dim = [];
i = 1;
while i <= numel(varargin)
    a = varargin{i};
    if (ischar(a) || isstring(a)) && i < numel(varargin)
        key = lower(char(a));
        if strcmp(key, 'method')
            m = lower(char(varargin{i + 1}));
            if ~strcmp(m, 'exact') && ~strcmp(m, 'approximate')
                error('Adytum:InvalidArgument', 'quantile: Method must be ''exact'' or ''approximate''');
            end
            i = i + 2;
            continue;
        end
    end
    if isempty(dim)
        dim = a;
    end
    i = i + 1;
end
ps = p(:);
if isvector(x)
    y = quantile_vec(x(:), ps);
    if isscalar(p)
        y = y(1);
    else
        y = reshape(y, size(p));
    end
    return;
end
[m, n] = size(x);
if isempty(dim)
    if m ~= 1
        dim = 1;
    else
        dim = 2;
    end
end
if dim == 1
    np = numel(ps);
    out = zeros(np, n);
    for j = 1:n
        out(:, j) = quantile_vec(x(:, j), ps);
    end
    y = out;
elseif dim == 2
    np = numel(ps);
    out = zeros(m, np);
    for i = 1:m
        out(i, :) = quantile_vec(x(i, :).', ps);
    end
    y = out;
else
    error('Adytum:InvalidArgument', 'quantile: dim must be 1 or 2');
end
end

function y = quantile_vec(x, p)
x = x(:);
x = x(~isnan(x));
x = sort(x);
n = numel(x);
ps = p(:);
if n == 0
    y = NaN * ones(size(ps));
    return;
elseif n == 1
    y = x(1) * ones(size(ps));
    return;
end
h = n * ps + 0.5;
lo = floor(h);
hi = ceil(h);
frac = h - lo;
lo = max(1, min(n, lo));
hi = max(1, min(n, hi));
y = (1 - frac) .* x(lo) + frac .* x(hi);
end
