function [gd, w] = grpdelay(b, a, n, Fs)
% GRPDELAY  Group delay of a digital filter.
% [gd,w] = grpdelay(b,a,n) evaluates the group delay
%   gd(w) = Re(z*A'(z)/A(z) - z*B'(z)/B(z)),  z = exp(j*w),
% at n equally spaced frequencies w in [0,pi] rad/sample (default n=512).
% If Fs is given, w is returned in Hz over [0,Fs/2].
if nargin < 2 || isempty(a)
  a = 1;
end
if nargin < 3 || isempty(n)
  n = 512;
end
b = b(:).';
a = a(:).';
w = linspace(0, pi, n);
gd = zeros(size(w));
for i = 1:numel(w)
  x = exp(-1i * w(i));
  nb = zeros(1, numel(b));
  db = zeros(1, numel(b));
  for k = 1:numel(b)
    nb(k) = b(k) * x^(k - 1);
    db(k) = -(k - 1) * b(k) * x^(k - 1);
  end
  na = zeros(1, numel(a));
  da = zeros(1, numel(a));
  for k = 1:numel(a)
    na(k) = a(k) * x^(k - 1);
    da(k) = -(k - 1) * a(k) * x^(k - 1);
  end
  if abs(sum(na)) < 1e-12 || abs(sum(nb)) < 1e-12
    dw = 1e-4;
    if w(i) > dw
      h1 = freq_eval(b, a, w(i) - dw);
      h2 = freq_eval(b, a, w(i) - 2 * dw);
    else
      h1 = freq_eval(b, a, w(i));
      h2 = freq_eval(b, a, w(i) + dw);
    end
    gd(i) = -angle(h1 * conj(h2)) / dw;
  else
    gd(i) = real(sum(da) / sum(na) - sum(db) / sum(nb));
  end
end
if nargin >= 4 && ~isempty(Fs)
  w = w * Fs / (2 * pi);
end
end

function v = freq_eval(b, a, w)
x = exp(-1i * w);
nb = 0;
for k = 1:numel(b)
  nb = nb + b(k) * x^(k - 1);
end
na = 0;
for k = 1:numel(a)
  na = na + a(k) * x^(k - 1);
end
v = nb / na;
end
