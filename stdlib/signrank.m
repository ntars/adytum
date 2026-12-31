function p = signrank(x, y)
% SIGNRANK  Two-sided Wilcoxon signed-rank test p-value.
x = x(:); y = y(:);
d = x - y;
d = d(d ~= 0);
n = numel(d);
if n == 0
    p = 1;
    return;
end
r = avg_ranks(abs(d));
W = sum(r(d > 0));
mu = n * (n + 1) / 4;
sigma = sqrt(n * (n + 1) * (2 * n + 1) / 24);
if sigma == 0
    p = 1;
else
    z = (W - mu) / sigma;
    p = 2 * (1 - normcdf(abs(z)));
    if p > 1, p = 1; end
end
end

function r = avg_ranks(v)
N = numel(v);
[sv, idx] = sort(v);
r = zeros(N, 1);
i = 1;
while i <= N
    j = i;
    while j < N && sv(j + 1) == sv(i)
        j = j + 1;
    end
    avg = (i + j) / 2;
    for k = i:j
        r(idx(k)) = avg;
    end
    i = j + 1;
end
end
