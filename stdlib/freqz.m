function [H, w] = freqz(b, a, n)
% FREQZ  Frequency response of a digital filter on n points in [0, pi].
%   [H, w] = freqz(b, a, n) returns the complex frequency response H and the
%   corresponding normalized frequency vector w.
if nargin < 2
  a = 1;
end
if nargin < 3
  n = 512;
end
w = linspace(0, pi, n);
H = zeros(size(w));
for i = 1:numel(w)
  z1 = exp(-1i * w(i));
  num = 0;
  for k = 1:numel(b)
    num = num + b(k) * z1^(k - 1);
  end
  den = 0;
  for k = 1:numel(a)
    den = den + a(k) * z1^(k - 1);
  end
  H(i) = num / den;
end
end
