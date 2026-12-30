function [x, fval, exitflag, output] = linprog(f, A, b, Aeq, beq, lb, ub, options)
% LINPROG  Linear programming: min f'*x s.t. A*x <= b, Aeq*x = beq, lb <= x <= ub.
%   x = linprog(f, A, b, Aeq, beq, lb, ub, options); any of A..options may be
%   omitted or [].
%   [x, fval, exitflag, output] = linprog(...)
%   exitflag: 1 optimal, 0 iteration limit, -2 infeasible, -3 unbounded.
%   Dense two-phase simplex with Bland's rule; intended for modest problems
%   (up to ~200 variables and constraints).
if nargin < 2, A = []; end
if nargin < 3, b = []; end
if nargin < 4, Aeq = []; end
if nargin < 5, beq = []; end
if nargin < 6, lb = []; end
if nargin < 7, ub = []; end
if nargin < 8, options = []; end
f = f(:);
n = numel(f);
if isempty(A), A = zeros(0, n); end
if isempty(b), b = zeros(0, 1); end
if isempty(Aeq), Aeq = zeros(0, n); end
if isempty(beq), beq = zeros(0, 1); end
if size(A, 2) ~= n || size(Aeq, 2) ~= n
  error('Adytum:InvalidArgument', 'linprog: constraint matrices must have numel(f) columns');
end
b = b(:);
beq = beq(:);
if numel(b) ~= size(A, 1) || numel(beq) ~= size(Aeq, 1)
  error('Adytum:InvalidArgument', 'linprog: right-hand side size does not match constraints');
end
if isempty(lb)
  lb = zeros(n, 1);
else
  lb = lb(:);
end
if isempty(ub)
  ub = inf(n, 1);
else
  ub = ub(:);
end
if numel(lb) ~= n || numel(ub) ~= n
  error('Adytum:InvalidArgument', 'linprog: lb/ub must have numel(f) entries');
end
maxiter = 1000;
if isstruct(options) && isfield(options, 'MaxIter') && ~isempty(options.MaxIter)
  maxiter = options.MaxIter;
end
% Shift x = y + l0 with y >= 0 (finite lower bounds folded into l0).
l0 = zeros(n, 1);
for i = 1:n
  if isfinite(lb(i))
    l0(i) = lb(i);
  end
end
Aub = A;
bub = b - A * l0;
for i = 1:n
  if isfinite(ub(i))
    row = zeros(1, n);
    row(i) = 1;
    Aub = [Aub; row];
    bub = [bub; ub(i) - l0(i)];
  end
end
Aeq2 = Aeq;
beq2 = beq - Aeq * l0;
m = size(Aub, 1);
p = size(Aeq2, 1);
% Standard form: columns [y (n) | slacks/surplus (m) | artificial (q)].
q = p;
for i = 1:m
  if bub(i) < 0
    q = q + 1;
  end
end
N = n + m + q;
T = zeros(m + p, N + 1);
basis = zeros(1, m + p);
artificial = zeros(1, N);
row = 0;
art_col = n + m;
for i = 1:m
  row = row + 1;
  if bub(i) >= 0
    T(row, 1:n) = Aub(i, :);
    T(row, n + i) = 1;
    T(row, N + 1) = bub(i);
    basis(row) = n + i;
  else
    T(row, 1:n) = -Aub(i, :);
    T(row, n + i) = -1;
    art_col = art_col + 1;
    T(row, art_col) = 1;
    T(row, N + 1) = -bub(i);
    basis(row) = art_col;
    artificial(art_col) = 1;
  end
end
for j = 1:p
  row = row + 1;
  if beq2(j) >= 0
    T(row, 1:n) = Aeq2(j, :);
    T(row, N + 1) = beq2(j);
  else
    T(row, 1:n) = -Aeq2(j, :);
    T(row, N + 1) = -beq2(j);
  end
  art_col = art_col + 1;
  T(row, art_col) = 1;
  basis(row) = art_col;
  artificial(art_col) = 1;
end
iterations = 0;
exitflag = 1;
message = 'Optimal solution found';
forbidden = artificial > 0;
% Phase I: minimise the sum of artificial variables.
if any(forbidden)
  cost1 = double(forbidden);
  [T, basis, status1, it1] = simplex_loop(T, basis, cost1, false(1, N), maxiter);
  iterations = iterations + it1;
  asum = cost1(basis) * T(:, N + 1);
  if status1 ~= 1 || asum > 1e-8
    x = l0;
    fval = f' * x;
    exitflag = -2;
    output = struct('iterations', iterations, 'algorithm', 'two-phase-simplex', ...
      'message', 'Infeasible');
    return;
  end
end
% Phase II: minimise f'*y with artificial columns forbidden.
cost2 = zeros(1, N);
cost2(1:n) = f';
[T, basis, status2, it2] = simplex_loop(T, basis, cost2, forbidden, maxiter);
iterations = iterations + it2;
if status2 == -3
  exitflag = -3;
  message = 'Unbounded';
elseif status2 == 0
  exitflag = 0;
  message = 'Iteration limit exceeded';
end
y = zeros(n, 1);
for i = 1:numel(basis)
  if basis(i) >= 1 && basis(i) <= n
    y(basis(i)) = T(i, N + 1);
  end
end
x = y + l0;
tol = 1e-8;
if exitflag ~= -2
  if ~isempty(A) && any(A * x > b + tol)
    error('Adytum:linprog:ConstraintViolation', 'linprog: solution violates inequality constraints');
  end
  if ~isempty(Aeq) && any(abs(Aeq * x - beq) > tol)
    error('Adytum:linprog:ConstraintViolation', 'linprog: solution violates equality constraints');
  end
  if any(x < lb - tol) || any(x > ub + tol)
    error('Adytum:linprog:ConstraintViolation', 'linprog: solution violates bounds');
  end
end
fval = f' * x;
output = struct('iterations', iterations, 'algorithm', 'two-phase-simplex', 'message', message);
end

function [T, basis, status, iters] = simplex_loop(T, basis, cost, forbidden, maxiter)
% Tableau simplex step loop with Bland's rule (anti-cycling).
m = numel(basis);
N = numel(cost);
iters = 0;
status = 0;
for it = 1:maxiter
  iters = it;
  cB = cost(basis);
  obj = cost - cB * T(:, 1:N);
  j = 0;
  for jj = 1:N
    if ~forbidden(jj) && obj(jj) < -1e-10
      j = jj;
      break;
    end
  end
  if j == 0
    status = 1;
    return;
  end
  col = T(:, j);
  best = inf;
  bi = 0;
  best_bvar = inf;
  for i = 1:m
    if col(i) > 1e-10
      r = T(i, N + 1) / col(i);
      if r < best - 1e-12 || (abs(r - best) <= 1e-12 && basis(i) < best_bvar)
        best = r;
        bi = i;
        best_bvar = basis(i);
      end
    end
  end
  if bi == 0
    status = -3;
    return;
  end
  piv = T(bi, j);
  T(bi, :) = T(bi, :) / piv;
  for k = 1:m
    if k ~= bi && abs(T(k, j)) > 0
      T(k, :) = T(k, :) - T(k, j) * T(bi, :);
    end
  end
  basis(bi) = j;
end
status = 0;
end
