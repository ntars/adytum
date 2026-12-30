function [x, fval, exitflag, output] = fsolve(fun, x0, options)
% FSOLVE  Solve fun(x) = 0: Newton's method with a central-difference
% Jacobian and backtracking line search.
if nargin < 3 || isempty(options)
  options = struct();
end
tolfun = 1e-6;
if isfield(options, 'TolFun') && ~isempty(options.TolFun)
  tolfun = options.TolFun;
end
tolx = 1e-8;
if isfield(options, 'TolX') && ~isempty(options.TolX)
  tolx = options.TolX;
end
n = numel(x0);
maxiter = 100 * n;
if isfield(options, 'MaxIter') && ~isempty(options.MaxIter)
  maxiter = options.MaxIter;
end
maxfev = 400 * n;
if isfield(options, 'MaxFunEvals') && ~isempty(options.MaxFunEvals)
  maxfev = options.MaxFunEvals;
end
shape = size(x0);
x = x0(:);
f = fun(reshape(x, shape));
f = f(:);
funcCount = 1;
exitflag = 0;
iterations = 0;
hbase = 6.055454452393343e-6;   % eps^(1/3)
J = zeros(numel(f), n);
for iter = 1:maxiter
  iterations = iter;
  nf = norm(f, inf);
  if nf <= tolfun
    exitflag = 1;
    break;
  end
  for j = 1:n
    xj = x(j);
    h = hbase * max(1, abs(xj));
    xp = x; xp(j) = xj + h;
    xm = x; xm(j) = xj - h;
    fp = fun(reshape(xp, shape)); fp = fp(:);
    fm = fun(reshape(xm, shape)); fm = fm(:);
    funcCount = funcCount + 2;
    J(:, j) = (fp - fm) / (2 * h);
  end
  dx = zeros(n, 1);
  ok = false;
  try
    dx = -J \ f;
    ok = all(~isnan(dx)) && all(~isinf(dx));
  catch
    ok = false;
  end
  if ~ok
    dx = -pinv(J) * f;
  end
  alpha = 1;
  accepted = false;
  xn = x; fn = f;
  for ls = 1:10
    xn = x + alpha * dx;
    fn = fun(reshape(xn, shape)); fn = fn(:);
    funcCount = funcCount + 1;
    if norm(fn, inf) < (1 - 1e-4 * alpha) * nf
      accepted = true;
      break;
    end
    alpha = alpha * 0.5;
  end
  if ~accepted
    alpha = 1e-3;
    xn = x + alpha * dx;
    fn = fun(reshape(xn, shape)); fn = fn(:);
    funcCount = funcCount + 1;
  end
  x = xn;
  f = fn;
  if norm(dx) <= tolx * (1 + norm(x)) && norm(f, inf) <= 10 * tolfun
    exitflag = 1;
    break;
  end
  if funcCount > maxfev
    exitflag = 0;
    break;
  end
end
if exitflag == 0 && norm(f, inf) <= tolfun
  exitflag = 1;
end
if exitflag == 0
  warning('Adytum:fsolve:NotConverged', sprintf('fsolve: did not converge (residual %g)', norm(f, inf)));
end
x = reshape(x, shape);
fval = f;
output = struct('iterations', iterations, 'funcCount', funcCount, ...
    'firstorderopt', norm(J' * f, inf), 'algorithm', 'newton-linesearch');
end
