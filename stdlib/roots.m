function r = roots(p)
% ROOTS  Roots of polynomial p (descending powers) via companion matrix.
p = p(:)';
n = numel(p);
while n > 1 && p(1) == 0
  p = p(2:end);
  n = n - 1;
end
if n <= 1
  r = zeros(0, 1);
  return;
end
if any(~isfinite(p))
  r = NaN(n - 1, 1);
  return;
end
c = p(2:end) / p(1);
if n == 2
  r = -c(1);
  return;
end
A = diag(ones(1, n - 2), -1);
A(1, :) = -c;
r = eig(A);
end
