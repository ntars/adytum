function x = lsqcurvefit(fun, x0, xd, yd)
% LSQCURVEFIT  Nonlinear least squares: min ||fun(x, xd) - yd||^2 (Gauss-Newton).
x = x0(:)';
yd = yd(:);
n = numel(x);
for iter = 1:100
  f0 = fun(x, xd);
  r = f0(:) - yd;
  J = zeros(numel(yd), n);
  for j = 1:n
    h = 1e-7 * max(1, abs(x(j)));
    xp = x;
    xp(j) = xp(j) + h;
    fp = fun(xp, xd);
    J(:, j) = (fp(:) - f0(:)) / h;
  end
  dx = J \ (-r);
  x = x + dx.';
  if max(abs(dx)) < 1e-12
    break;
  end
end
end
