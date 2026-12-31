function [sos, g] = tf2sos(b, a)
% TF2SOS  Convert transfer function coefficients to second-order sections.
% [sos,g] = tf2sos(b,a) factors the z-domain transfer function
% B(z^-1)/A(z^-1) into real second-order sections sos (L-by-6 rows
% [b0 b1 b2 a0 a1 a2]) and overall gain g, so that
% sos2tf(sos,g) reproduces the normalized transfer function.
b = b(:).';
a = a(:).';
if isempty(a) || all(a == 0) || a(1) == 0
  error('Adytum:InvalidArgument', 'tf2sos: denominator must have a nonzero leading term');
end
if all(b == 0)
  sos = [0 0 0 1 0 0];
  g = 0;
  return;
end
b = b / a(1);
a = a / a(1);
% Separate any pure delay (leading zeros of the numerator).
d = 0;
while numel(b) > 1 && b(1) == 0
  b = b(2:end);
  d = d + 1;
end
N = max(numel(b), numel(a)) - 1;
bp = [b, zeros(1, N + 1 - numel(b))];
ap = [a, zeros(1, N + 1 - numel(a))];
z = roots(bp);
p = roots(ap);
k = bp(1);
[sos0, g] = zp2sos(z, p, k);
if d > 0
  drows = zeros(0, 6);
  while d >= 2
    drows = [drows; 0 0 1 1 0 0];
    d = d - 2;
  end
  if d == 1
    drows = [drows; 0 1 0 1 0 0];
  end
  sos = [drows; sos0];
else
  sos = sos0;
end
end
