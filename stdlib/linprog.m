function [x, fval] = linprog(f, A, b)
% LINPROG  Minimise f'*x subject to A*x <= b, x >= 0 (textbook simplex).
f = f(:)';
n = numel(f);
if nargin < 2 || isempty(A)
  x = zeros(n, 1);
  fval = 0;
  return;
end
[m, nc] = size(A);
if nc ~= n
  error('Adytum:InvalidArgument', 'linprog: A must have numel(f) columns');
end
b = b(:);
if any(b < 0)
  error('Adytum:InvalidArgument', 'linprog: b must be non-negative (x >= 0)');
end
T = [A eye(m) b];
cost = [f zeros(1, m)];
basis = (n + 1):(n + m);
for iter = 1:500
  cB = cost(basis);
  obj = cost - cB * T(:, 1:(n + m));
  [mn, j] = min(obj);
  if mn >= -1e-12
    break;
  end
  col = T(:, j);
  ratios = inf(1, m);
  for i = 1:m
    if col(i) > 1e-12
      ratios(i) = T(i, end) / col(i);
    end
  end
  [rmin, i] = min(ratios);
  if ~isfinite(rmin)
    error('Adytum:InvalidArgument', 'linprog: problem is unbounded');
  end
  piv = T(i, j);
  T(i, :) = T(i, :) / piv;
  for k = 1:m
    if k ~= i
      T(k, :) = T(k, :) - T(k, j) * T(i, :);
    end
  end
  basis(i) = j;
end
xall = zeros(n + m, 1);
xall(basis) = T(:, end);
x = zeros(n, 1);
for i = 1:n
  x(i) = xall(i);
end
fval = f * x;
end
