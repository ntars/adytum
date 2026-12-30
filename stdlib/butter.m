function [b, a] = butter(n, Wn)
% BUTTER  Digital Butterworth low-pass filter (bilinear transform).
if nargin < 1
  n = 1;
end
if nargin < 2
  Wn = 0.5;
end
if Wn <= 0 || Wn >= 1
  error('Adytum:InvalidArgument', 'butter: Wn must be in (0, 1)');
end
om = tan(pi * Wn / 2);
p = zeros(1, n);
for k = 1:n
  p(k) = om * exp(1i * pi * (2 * k + n - 1) / (2 * n));
end
den = real(poly(p));
num = real(den(end));
a = real(bilinpoly(den));
b = real(bilinpoly(num, n));
b = b / a(1);
a = a / a(1);
end
