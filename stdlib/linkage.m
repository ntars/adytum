function Z = linkage(X, method, metric)
% LINKAGE  Agglomerative hierarchical cluster tree from pairwise distances.
% Z = linkage(X,method,metric) treats the rows of X as observations and
% returns an (n-1)-by-3 matrix: each row [i j d] merges clusters i and j at
% distance d. New clusters are numbered n+1, n+2, ... in merge order.
% Supported methods: 'single' (default), 'complete', 'average', 'weighted'.
if nargin < 2 || isempty(method)
  method = 'single';
end
if nargin < 3 || isempty(metric)
  metric = 'euclidean';
end
method = lower(char(method));
metric = lower(char(metric));
[n, p] = size(X);
if n < 2
  Z = zeros(0, 3);
  return;
end
D = zeros(n, n);
for i = 1:n-1
  for j = i+1:n
    if strcmp(metric, 'cityblock')
      d = 0;
      for c = 1:p
        d = d + abs(X(i, c) - X(j, c));
      end
    elseif strcmp(metric, 'chebyshev')
      d = 0;
      for c = 1:p
        d = max(d, abs(X(i, c) - X(j, c)));
      end
    elseif strcmp(metric, 'cosine')
      num = 0; na = 0; nb = 0;
      for c = 1:p
        num = num + X(i, c) * X(j, c);
        na = na + X(i, c)^2;
        nb = nb + X(j, c)^2;
      end
      d = 1 - num / sqrt(na * nb);
    else
      d = 0;
      for c = 1:p
        d = d + (X(i, c) - X(j, c))^2;
      end
      d = sqrt(d);
    end
    D(i, j) = d;
    D(j, i) = d;
  end
end
N = 2 * n - 1;
Dall = Inf(N, N);
Dall(1:n, 1:n) = D;
for i = 1:n
  Dall(i, i) = 0;
end
sz = ones(N, 1);
active = false(1, N);
active(1:n) = true;
Z = zeros(n - 1, 3);
for step = 1:n-1
  best = Inf;
  bi = 0;
  bj = 0;
  for i = 1:N
    if ~active(i)
      continue;
    end
    for j = i+1:N
      if ~active(j)
        continue;
      end
      if Dall(i, j) < best
        best = Dall(i, j);
        bi = i;
        bj = j;
      end
    end
  end
  newi = n + step;
  Z(step, :) = [bi, bj, best];
  sz(newi) = sz(bi) + sz(bj);
  active(bi) = false;
  active(bj) = false;
  active(newi) = true;
  for k = 1:N
    if ~active(k)
      continue;
    end
    if strcmp(method, 'single')
      v = min(Dall(bi, k), Dall(bj, k));
    elseif strcmp(method, 'complete')
      v = max(Dall(bi, k), Dall(bj, k));
    elseif strcmp(method, 'average')
      v = (sz(bi) * Dall(bi, k) + sz(bj) * Dall(bj, k)) / (sz(bi) + sz(bj));
    elseif strcmp(method, 'weighted')
      v = 0.5 * (Dall(bi, k) + Dall(bj, k));
    else
      error('Adytum:InvalidArgument', 'linkage: unsupported linkage method');
    end
    Dall(newi, k) = v;
    Dall(k, newi) = v;
  end
end
end
