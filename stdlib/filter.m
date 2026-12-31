function [y, zf] = filter(b, a, x, zi)
% FILTER  Direct-form IIR filter; optional initial state zi (DF2T).
if nargin < 4
  n = numel(x);
  y = zeros(1, n);
  nb = numel(b); na = numel(a);
  for n = 1:numel(x)
    acc = 0;
    for k = 1:nb
      if n-k+1 >= 1
        acc = acc + b(k) * x(n-k+1);
      end
    end
    for k = 2:na
      if n-k+1 >= 1
        acc = acc - a(k) * y(n-k+1);
      end
    end
    y(n) = acc / a(1);
  end
  zf = [];
  return;
end
scale = a(1);
b = b / scale;
a = a / scale;
m = max(numel(a), numel(b)) - 1;
bp = zeros(1, m + 1);
bp(1:numel(b)) = b;
ap = zeros(1, m + 1);
ap(1:numel(a)) = a;
z = zeros(m, 1);
if numel(zi) >= m
  z = zi(1:m);
end
xv = x(:)';
n = numel(xv);
y = zeros(1, n);
for n1 = 1:n
  if m > 0
    y(n1) = bp(1) * xv(n1) + z(1);
    for k = 1:(m - 1)
      z(k) = bp(k + 1) * xv(n1) + z(k + 1) - ap(k + 1) * y(n1);
    end
    z(m) = bp(m + 1) * xv(n1) - ap(m + 1) * y(n1);
  else
    y(n1) = bp(1) * xv(n1);
  end
end
zf = z;
end
