function r = corr(x, y, varargin)
% CORR  Correlation coefficient of two vectors (Pearson or Spearman).
type = 'pearson';
i = 1;
while i + 1 <= numel(varargin)
    key = lower(char(varargin{i}));
    if strcmp(key, 'type')
        type = lower(char(varargin{i + 1}));
        i = i + 2;
    else
        i = i + 1;
    end
end
if strcmp(type, 'spearman')
    x = tiedrank(x);
    y = tiedrank(y);
end
x = x(:) - mean(x(:));
y = y(:) - mean(y(:));
r = sum(x .* y) / sqrt(sum(x .* x) * sum(y .* y));
end

function r = tiedrank(v)
v = v(:);
n = numel(v);
[xs, idx] = sort(v);
r = zeros(n, 1);
i = 1;
while i <= n
    j = i;
    while j < n && xs(j + 1) == xs(j)
        j = j + 1;
    end
    avg = (i + j) / 2;
    for k = i:j
        r(idx(k)) = avg;
    end
    i = j + 1;
end
end
