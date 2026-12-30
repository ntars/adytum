function [x, fval, exitflag, output] = fminsearch(fun, x0, options)
% FMINSEARCH  Unconstrained minimization via the Nelder-Mead simplex.
%   x = fminsearch(fun, x0) minimizes fun(x) starting from x0.
%   [x, fval, exitflag, output] = fminsearch(...) returns the value, an exit
%   flag (1 converged, 0 not converged) and iteration statistics.
if nargin < 3 || isempty(options)
  options = struct();
end
tolx = 1e-6;
if isfield(options, 'TolX') && ~isempty(options.TolX)
  tolx = options.TolX;
end
tolfun = 1e-6;
if isfield(options, 'TolFun') && ~isempty(options.TolFun)
  tolfun = options.TolFun;
end
n = numel(x0);
maxiter = 200 * n;
if isfield(options, 'MaxIter') && ~isempty(options.MaxIter)
  maxiter = options.MaxIter;
end
maxfev = 200 * n;
if isfield(options, 'MaxFunEvals') && ~isempty(options.MaxFunEvals)
  maxfev = options.MaxFunEvals;
end
shape = size(x0);
x0v = x0(:);
rho = 1; chi = 2; gamma = 0.5; sigma = 0.5;
V = zeros(n, n + 1);
V(:, 1) = x0v;
for i = 1:n
  y = x0v;
  if y(i) == 0
    y(i) = 0.00025;
  else
    y(i) = y(i) * 1.05;
  end
  V(:, i + 1) = y;
end
fv = zeros(n + 1, 1);
fevals = 0;
for i = 1:(n + 1)
  fv(i) = fun(reshape(V(:, i), shape));
  fevals = fevals + 1;
end
exitflag = 0;
iterations = 0;
for iter = 1:maxiter
  iterations = iter;
  [fs, order] = sort(fv);
  V = V(:, order);
  fv = fs;
  diam = 0;
  for i = 2:(n + 1)
    diam = max(diam, norm(V(:, i) - V(:, 1)));
  end
  if diam <= tolx && (max(fv) - fv(1)) <= tolfun
    exitflag = 1;
    break;
  end
  xbar = sum(V(:, 1:n), 2) / n;
  xn = V(:, n + 1);
  fn = fv(n + 1);
  xr = xbar + rho * (xbar - xn);
  fr = fun(reshape(xr, shape)); fevals = fevals + 1;
  if fr < fv(1)
    xe = xbar + chi * (xr - xbar);
    fe = fun(reshape(xe, shape)); fevals = fevals + 1;
    if fe < fr
      V(:, n + 1) = xe; fv(n + 1) = fe;
    else
      V(:, n + 1) = xr; fv(n + 1) = fr;
    end
  elseif fr < fv(n)
    V(:, n + 1) = xr; fv(n + 1) = fr;
  else
    if fr < fn
      xc = xbar + gamma * (xr - xbar);
      fc = fun(reshape(xc, shape)); fevals = fevals + 1;
      if fc <= fr
        V(:, n + 1) = xc; fv(n + 1) = fc;
      else
        for i = 2:(n + 1)
          V(:, i) = V(:, 1) + sigma * (V(:, i) - V(:, 1));
          fv(i) = fun(reshape(V(:, i), shape)); fevals = fevals + 1;
        end
      end
    else
      xc = xbar - gamma * (xbar - xn);
      fc = fun(reshape(xc, shape)); fevals = fevals + 1;
      if fc < fv(n)
        V(:, n + 1) = xc; fv(n + 1) = fc;
      else
        for i = 2:(n + 1)
          V(:, i) = V(:, 1) + sigma * (V(:, i) - V(:, 1));
          fv(i) = fun(reshape(V(:, i), shape)); fevals = fevals + 1;
        end
      end
    end
  end
  if fevals > maxfev
    exitflag = 0;
    break;
  end
end
if exitflag == 0
  warning('Adytum:fminsearch:NotConverged', ...
    sprintf('fminsearch: did not converge (%d iterations, %d function evaluations)', iterations, fevals));
end
x = reshape(V(:, 1), shape);
fval = fv(1);
output = struct('iterations', iterations, 'funcCount', fevals, ...
  'algorithm', 'Nelder-Mead simplex direct search');
end
