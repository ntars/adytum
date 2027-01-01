function y = kurtosis(x, flag, dim)
% KURTOSIS  Sample kurtosis (fourth standardized moment, not excess).
%   kurtosis(x)          biased (flag = 1, default)
%   kurtosis(x,0)        bias-corrected estimator
%   kurtosis(x,flag,dim) reduce along dimension dim
%   kurtosis(...,'all')  reduce over all elements
if nargin < 2 || isempty(flag), flag = 1; end
allflag = false;
dim_given = false;
if nargin >= 3 && ~isempty(dim)
    if ischar(dim) || isstring(dim)
        if strcmpi(char(dim), 'all')
            allflag = true;
        else
            error('Adytum:InvalidArgument', 'kurtosis: dim must be a positive integer or ''all''');
        end
    else
        dim = double(dim);
        dim_given = true;
    end
end
if allflag
    y = kurt_vec(x(:), flag);
    return;
end
if isvector(x)
    y = kurt_vec(x(:), flag);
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
        out(j) = kurt_vec(x(:, j), flag);
    end
    y = out;
elseif dim == 2
    out = zeros(m, 1);
    for i = 1:m
        out(i) = kurt_vec(x(i, :), flag);
    end
    y = out;
else
    error('Adytum:InvalidArgument', 'kurtosis: dim must be 1 or 2');
end
end

function y = kurt_vec(v, flag)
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
k = mean(d .^ 4) / (m2 * m2);
if flag == 0
    if n < 4
        y = NaN;
    else
        y = ((n + 1) * k - 3 * (n - 1)) * (n - 1) / ((n - 2) * (n - 3)) + 3;
    end
else
    y = k;
end
end
