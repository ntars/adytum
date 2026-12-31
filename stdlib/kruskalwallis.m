function p = kruskalwallis(varargin)
% KRUSKALWALLIS  Kruskal-Wallis test p-value (chi-square approximation).
if nargin == 1 && iscell(varargin{1})
    groups = varargin{1};
else
    groups = varargin;
end
k = numel(groups);
allv = [];
sizes = zeros(1, k);
for i = 1:k
    gi = groups{i}(:);
    sizes(i) = numel(gi);
    allv = [allv; gi];
end
N = numel(allv);
r = avg_ranks(allv);
pos = 0;
H = 0;
for i = 1:k
    Ri = sum(r(pos + 1:pos + sizes(i)));
    H = H + Ri^2 / sizes(i);
    pos = pos + sizes(i);
end
H = 12 / (N * (N + 1)) * H - 3 * (N + 1);
p = 1 - chi2cdf(H, k - 1);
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
    for m = i:j
        r(idx(m)) = avg;
    end
    i = j + 1;
end
end
