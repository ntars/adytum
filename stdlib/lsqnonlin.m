function x = lsqnonlin(fun, x0)
% LSQNONLIN  Nonlinear least squares: min ||fun(x)||^2 (Gauss-Newton).
x = x0(:)';
n = numel(x);
for iter = 1:100
  f0 = fun(x);
  r = f0(:);
  J = zeros(numel(r), n);
  for j = 1:n
    h = 1e-7 * max(1, abs(x(j)));
    xp = x;
    xp(j) = xp(j) + h;
    fp = fun(xp);
    J(:, j) = (fp(:) - f0(:)) / h;
  end
  dx = J \ (-r);
  x = x + dx.';
  if max(abs(dx)) < 1e-12
    break;
  end
end
end
