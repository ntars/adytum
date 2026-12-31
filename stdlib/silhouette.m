function s = silhouette(X, clusters)
% SILHOUETTE  Silhouette values for a clustering of rows of X.
n = size(X, 1);
s = zeros(n, 1);
labels = unique(clusters);
for i = 1:n
    own = clusters(i);
    same = find(clusters == own);
    if numel(same) > 1
        a = 0;
        for j = 1:numel(same)
            if same(j) ~= i
                a = a + norm(X(i, :) - X(same(j), :));
            end
        end
        a = a / (numel(same) - 1);
    else
        a = 0;
    end
    b = Inf;
    for k = 1:numel(labels)
        if labels(k) == own, continue; end
        other = find(clusters == labels(k));
        if isempty(other), continue; end
        d = 0;
        for j = 1:numel(other)
            d = d + norm(X(i, :) - X(other(j), :));
        end
        d = d / numel(other);
        if d < b, b = d; end
    end
    if ~isfinite(b) || a == 0
        s(i) = 0;
    else
        s(i) = (b - a) / max(a, b);
    end
end
end
