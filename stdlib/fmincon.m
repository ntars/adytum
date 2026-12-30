function [x, fval] = fmincon(fun, x0, A, b)
% FMINCON  Constrained minimisation by a quadratic penalty and gradient descent.
x = x0(:)';
n = numel(x);
rho = 10;
for outer = 1:10
  for iter = 1:400
    p = @(v) fun(v) + rho * penalty(v, A, b);
    g = numgrad(p, x);
    d = -g;
    if norm(g) < 1e-10
      break;
    end
    t = 1;
    f0 = p(x);
    for ls = 1:30
      xn = x + t * d;
      if p(xn) <= f0 + 1e-4 * t * (g * d')
        break;
      end
      t = t * 0.5;
    end
    x = x + t * d;
    if norm(t * d) < 1e-12
      break;
    end
  end
  rho = rho * 10;
end
fval = fun(x);
end
