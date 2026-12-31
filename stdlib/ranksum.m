function p = ranksum(x, y)
% RANKSUM  Two-sample Wilcoxon rank-sum test p-value (normal approximation).
x = x(:); y = y(:);
n1 = numel(x); n2 = numel(y);
allv = [x; y];
N = numel(allv);
r = avg_ranks(allv);
R1 = sum(r(1:n1));
U = R1 - n1 * (n1 + 1) / 2;
mu = n1 * n2 / 2;
sigma = sqrt(n1 * n2 * (N + 1) / 12);
z = (U - mu) / sigma;
p = 2 * (1 - normcdf(abs(z)));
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
