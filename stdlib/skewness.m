function y = skewness(x, flag, dim)
% SKEWNESS  Sample skewness (third standardized moment).
%   skewness(x)          biased (flag = 1, default)
%   skewness(x,0)        bias-corrected estimator
%   skewness(x,flag,dim) reduce along dimension dim
%   skewness(...,'all')  reduce over all elements
if nargin < 2 || isempty(flag), flag = 1; end
allflag = false;
dim_given = false;
if nargin >= 3 && ~isempty(dim)
    if ischar(dim) || isstring(dim)
        if strcmpi(char(dim), 'all')
            allflag = true;
        else
            error('Adytum:InvalidArgument', 'skewness: dim must be a positive integer or ''all''');
        end
    else
        dim = double(dim);
        dim_given = true;
    end
end
if allflag
    y = skew_vec(x(:), flag);
    return;
end
if isvector(x)
    y = skew_vec(x(:), flag);
    return;
end
[m, n] = size(x);
if ~dim_given
    if m ~= 1
        dim = 1;
    else
        dim = 2;
    end
end
if dim == 1
    out = zeros(1, n);
    for j = 1:n
        out(j) = skew_vec(x(:, j), flag);
    end
    y = out;
elseif dim == 2
    out = zeros(m, 1);
    for i = 1:m
        out(i) = skew_vec(x(i, :), flag);
    end
    y = out;
else
    error('Adytum:InvalidArgument', 'skewness: dim must be 1 or 2');
end
end

function y = skew_vec(v, flag)
v = v(:);
v = v(~isnan(v));
n = numel(v);
if n == 0
    y = NaN;
    return;
end
m = mean(v);
d = v - m;
m2 = mean(d .^ 2);
if m2 == 0
    y = NaN;
    return;
end
s = mean(d .^ 3) / (m2 ^ 1.5);
if flag == 0
    if n < 3
        y = NaN;
    else
        y = s * sqrt(n * (n - 1)) / (n - 2);
    end
else
    y = s;
end
end
