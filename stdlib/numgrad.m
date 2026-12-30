function g = numgrad(f, x)
% NUMGRAD  Central finite-difference gradient of f at row vector x.
h = 1e-6;
n = numel(x);
g = zeros(1, n);
for j = 1:n
  xp = x;
  xm = x;
  xp(j) = xp(j) + h;
  xm(j) = xm(j) - h;
  g(j) = (f(xp) - f(xm)) / (2 * h);
end
end
