function [x, fval] = fsolve(fun, x0)
% Newton-ish secant iteration for fun(x) = 0.
x = x0;
for iter = 1:100
  f = fun(x);
  h = 1e-7;
  df = (fun(x + h) - f) / h;
  if df == 0
    break;
  end
  x = x - f / df;
  if abs(f) < 1e-12
    break;
  end
end
fval = fun(x);
end
