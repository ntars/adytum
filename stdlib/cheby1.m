function [b, a] = cheby1(n, Rp, Wn)
% CHEBY1  Digital Chebyshev Type I low-pass filter (bilinear transform).
if nargin < 1
  n = 1;
end
if nargin < 2
  Rp = 1;
end
if nargin < 3
  Wn = 0.5;
end
if Wn <= 0 || Wn >= 1
  error('Adytum:InvalidArgument', 'cheby1: Wn must be in (0, 1)');
end
eps2 = 10^(Rp / 10) - 1;
eps_ = sqrt(eps2);
mu = log(1 / eps_ + sqrt(1 / eps_^2 + 1)) / n;
om = tan(pi * Wn / 2);
p = zeros(1, n);
for k = 1:n
  th = pi * (2 * k - 1) / (2 * n);
  p(k) = om * (-sinh(mu) * sin(th) + 1i * cosh(mu) * cos(th));
end
den = real(poly(p));
gnum = real(den(end));
if mod(n, 2) == 0
  gnum = gnum / sqrt(1 + eps2);
end
a = real(bilinpoly(den));
b = real(bilinpoly(gnum, n));
b = b / a(1);
a = a / a(1);
end
