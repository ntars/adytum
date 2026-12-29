function [idx, C] = kmeans(X, k)
% KMEANS  Lloyd k-means clustering with deterministic initial centroids.
n = size(X, 1);
C = X(1:k, :);
idx = zeros(n, 1);
for iter = 1:50
  for i = 1:n
    best = 1;
    bd = inf;
    for j = 1:k
      d = sum((X(i, :) - C(j, :)) .^ 2);
      if d < bd
        bd = d;
        best = j;
      end
    end
    idx(i) = best;
  end
  for j = 1:k
    sel = idx == j;
    if any(sel)
      C(j, :) = mean(X(sel, :), 1);
    end
  end
end
end
