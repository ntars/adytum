function w = blackmanharris(n, style)
% BLACKMANHARRIS  Four-term Blackman-Harris window.
% w = blackmanharris(n) returns the symmetric window
%   w(k) = a0 - a1*cos(2*pi*k/(n-1)) + a2*cos(4*pi*k/(n-1))
%          - a3*cos(6*pi*k/(n-1)),  k = 0..n-1,
% with a0=0.35875, a1=0.48829, a2=0.14128, a3=0.01168.
% blackmanharris(n,'periodic') uses n in the denominator (DFT-friendly).
if nargin < 1
  error('Adytum:InvalidArgument', 'blackmanharris: requires a window length');
end
if numel(n) ~= 1 || n < 1 || n ~= floor(n)
  error('Adytum:InvalidArgument', 'blackmanharris: n must be a positive integer');
end
periodic = false;
if nargin >= 2 && ~isempty(style)
  opt = lower(char(style));
  if strcmp(opt, 'periodic')
    periodic = true;
  elseif strcmp(opt, 'symmetric')
    periodic = false;
  else
    error('Adytum:InvalidArgument', 'blackmanharris: style must be symmetric or periodic');
  end
end
if n == 1
  w = 1;
  return;
end
if periodic
  d = n;
else
  d = n - 1;
end
k = (0:n-1)';
a0 = 0.35875;
a1 = 0.48829;
a2 = 0.14128;
a3 = 0.01168;
w = a0 - a1 * cos(2 * pi * k / d) + a2 * cos(4 * pi * k / d) - a3 * cos(6 * pi * k / d);
end
