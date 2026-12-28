function idx = discretize(x, edges)
% DISCRETIZE  Bin indices for x given increasing edges.
%   Bin k covers [edges(k), edges(k+1)); the last edge belongs to the last
%   bin. Out-of-range values get NaN.
m = numel(edges);
idx = zeros(size(x)) + NaN;
for j = 1:numel(x)
    v = x(j);
    if v < edges(1) || v > edges(m)
        continue;
    end
    if v == edges(m)
        idx(j) = m - 1;
        continue;
    end
    for k = 1:m - 1
        if v >= edges(k) && v < edges(k + 1)
            idx(j) = k;
            break;
        end
    end
end
end
