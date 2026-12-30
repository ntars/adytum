function L = watershed(A)
% WATERSHED  Simplified immersion watershed: flood pixels in increasing
% intensity order, growing basins from the lowest unlabelled pixels.
[m, n] = size(A);
L = zeros(m, n);
vals = sort(A(:));
order = zeros(numel(A), 1);
k = 0;
for v = vals(:)'
  k = k + 1;
  order(k) = v;
end
% process pixels ordered by intensity (stable via find scan)
flat = A(:);
[~, idx] = sort(flat);
nextlabel = 0;
for ii = 1:numel(idx)
  p = idx(ii);
  i = mod(p - 1, m) + 1;
  j = floor((p - 1) / m) + 1;
  if L(i, j) ~= 0
    continue;
  end
  bestl = 0;
  bestv = inf;
  for d = [-1 0; 1 0; 0 -1; 0 1]'
    ni = i + d(1);
    nj = j + d(2);
    if ni >= 1 && ni <= m && nj >= 1 && nj <= n && L(ni, nj) ~= 0 && A(ni, nj) < bestv
      bestv = A(ni, nj);
      bestl = L(ni, nj);
    end
  end
  if bestl == 0
    nextlabel = nextlabel + 1;
    L(i, j) = nextlabel;
  else
    L(i, j) = bestl;
  end
end
end
