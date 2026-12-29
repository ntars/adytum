function y = besselj(n, x)
% BESSELJ  Bessel function J_n(x) for non-negative integer n (power series).
y = zeros(size(x));
for i = 1:numel(x)
  xx = x(i);
  s = 0;
  for k = 0:40
    s = s + ((-1)^k / (gamma(k + 1) * gamma(n + k + 1))) * (xx / 2)^(2 * k + n);
  end
  y(i) = s;
end
end
