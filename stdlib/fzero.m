function [x, fval, exitflag, output] = fzero(fun, x0, options)
% FZERO  Root of a scalar function of one variable.
%   x = fzero(fun, x0) accepts a scalar guess (a bracket is searched by
%   expanding around the guess) or a two-element interval [a b].
%   Uses Brent's method (inverse quadratic interpolation / secant / bisection).
if nargin < 3 || isempty(options)
  options = struct();
end
tolx = 1e-8;
if isfield(options, 'TolX') && ~isempty(options.TolX)
  tolx = options.TolX;
end
maxiter = 200;
if isfield(options, 'MaxIter') && ~isempty(options.MaxIter)
  maxiter = options.MaxIter;
end
maxfev = 400;
if isfield(options, 'MaxFunEvals') && ~isempty(options.MaxFunEvals)
  maxfev = options.MaxFunEvals;
end
EPS = 2.220446049250313e-16;
fevals = 0;
exitflag = 0;
iter = 0;
if numel(x0) == 2 && ~isscalar(x0)
  a = x0(1); b = x0(2);
  fa = fun(a); fb = fun(b); fevals = 2;
  if fa == 0
    x = a; fval = fa; exitflag = 1;
    output = struct('iterations', 0, 'funcCount', fevals, 'algorithm', 'brent');
    return;
  end
  if fb == 0
    x = b; fval = fb; exitflag = 1;
    output = struct('iterations', 0, 'funcCount', fevals, 'algorithm', 'brent');
    return;
  end
  if fa * fb > 0
    error('Adytum:fzero:NoBracket', 'fzero: the function values at the interval endpoints must differ in sign');
  end
else
  g = x0;
  fg = fun(g); fevals = 1;
  if abs(fg) <= tolx
    x = g; fval = fg; exitflag = 1;
    output = struct('iterations', 0, 'funcCount', fevals, 'algorithm', 'brent');
    return;
  end
  dx = max(abs(g) * 0.01, 0.01);
  a = g; b = g; fa = fg; fb = fg;
  found = false;
  for k = 1:40
    xr = g + dx;
    fr = fun(xr); fevals = fevals + 1;
    if abs(fr) <= tolx
      x = xr; fval = fr; exitflag = 1;
      output = struct('iterations', k, 'funcCount', fevals, 'algorithm', 'brent');
      return;
    end
    if fa * fr < 0
      b = xr; fb = fr; found = true;
      break;
    end
    xl = g - dx;
    fl = fun(xl); fevals = fevals + 1;
    if abs(fl) <= tolx
      x = xl; fval = fl; exitflag = 1;
      output = struct('iterations', k, 'funcCount', fevals, 'algorithm', 'brent');
      return;
    end
    if fa * fl < 0
      a = xl; fa = fl; b = g; fb = fg; found = true;
      break;
    end
    dx = dx * 1.6;
  end
  if ~found
    error('Adytum:fzero:NoBracket', 'fzero: could not find a sign change around the initial guess');
  end
end
% Brent's method on the bracket [a, b] with fa*fb <= 0.
c = b; fc = fb;
d = b - a; e = d;
x = b; fval = fb;
for iter = 1:maxiter
  if (fb > 0 && fc > 0) || (fb < 0 && fc < 0)
    c = a; fc = fa; e = b - a; d = e;
  end
  if abs(fc) < abs(fb)
    a = b; b = c; c = a;
    fa = fb; fb = fc; fc = fa;
  end
  tol1 = 2 * EPS * abs(b) + 0.5 * tolx;
  xm = 0.5 * (c - b);
  if abs(xm) <= tol1 || fb == 0
    x = b; fval = fb; exitflag = 1;
    break;
  end
  if abs(e) >= tol1 && abs(fa) > abs(fb)
    s = fb / fa;
    if a == c
      p = 2 * xm * s;
      q = 1 - s;
    else
      q = fa / fc;
      r = fb / fc;
      p = s * (2 * xm * q * (q - r) - (b - a) * (r - 1));
      q = (q - 1) * (r - 1) * (s - 1);
    end
    if p > 0
      q = -q;
    end
    p = abs(p);
    min1 = 3 * xm * q - abs(tol1 * q);
    min2 = abs(e * q);
    if 2 * p < min(min1, min2)
      e = d; d = p / q;
    else
      d = xm; e = d;
    end
  else
    d = xm; e = d;
  end
  a = b; fa = fb;
  if abs(d) > tol1
    b = b + d;
  else
    if xm > 0
      b = b + tol1;
    else
      b = b - tol1;
    end
  end
  fb = fun(b); fevals = fevals + 1;
  x = b; fval = fb;
  if fevals > maxfev
    exitflag = 0;
    break;
  end
end
output = struct('iterations', iter, 'funcCount', fevals, 'algorithm', 'brent');
end
