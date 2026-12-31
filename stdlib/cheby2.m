function [b, a] = cheby2(n, Rs, Wn)
% CHEBY2  Digital Chebyshev Type II low-pass filter (bilinear transform).
% [b,a] = cheby2(n,Rs,Wn) designs an order-n inverse Chebyshev low-pass
% filter with stopband attenuation Rs dB at the normalized frequency Wn
% (1 corresponds to pi rad/sample). The passband is maximally flat and the
% stopband is equiripple, with transmission zeros on the imaginary axis.
if nargin < 1
  n = 1;
end
if nargin < 2
  Rs = 20;
end
if nargin < 3
  Wn = 0.5;
end
if n < 1 || n ~= floor(n)
  error('Adytum:InvalidArgument', 'cheby2: filter order must be a positive integer');
end
if Rs <= 0
  error('Adytum:InvalidArgument', 'cheby2: Rs must be positive');
end
if Wn <= 0 || Wn >= 1
  error('Adytum:InvalidArgument', 'cheby2: Wn must be in (0, 1)');
end
% Inverse Chebyshev prototype. The stopband-edge attenuation Rs fixes
% eps^2 = 10^(Rs/10) - 1, and the prototype poles are the reciprocals of
% the Chebyshev Type I poles computed with the same parameter.
eps2 = 10^(Rs / 10) - 1;
eps_ = sqrt(eps2);
mu = asinh(eps_) / n;
om = tan(pi * Wn / 2);
p = zeros(1, n);
for k = 1:n
  th = pi * (2 * k - 1) / (2 * n);
  pk = -sinh(mu) * sin(th) + 1i * cosh(mu) * cos(th);
  p(k) = om / pk;
end
den = real(poly(p));
num = 1;
for k = 1:floor(n / 2)
  th = pi * (2 * k - 1) / (2 * n);
  wz = om / cos(th);
  num = conv(num, [1, 0, wz^2]);
end
% Set the DC gain of the analog prototype to one.
gnum = real(den(end) / num(end));
num = gnum * num;
a = real(bilinpoly(den, n));
b = real(bilinpoly(num, n));
b = b / a(1);
a = a / a(1);
end
