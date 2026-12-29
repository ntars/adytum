function p = legendre(n, x)
% LEGENDRE  Legendre polynomial P_n(x).
p0 = ones(size(x));
if n == 0
  p = p0;
  return;
end
p1 = x;
if n == 1
  p = p1;
  return;
end
for k = 2:n
  p2 = ((2 * k - 1) * x .* p1 - (k - 1) * p0) / k;
  p0 = p1;
  p1 = p2;
end
p = p1;
end
