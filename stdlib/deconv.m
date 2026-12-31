function [q, r] = deconv(b, a)
% DECONV  Polynomial division: b = conv(a, q) + r (r has the length of b).
b = b(:)'; a = a(:)';
while numel(a) > 1 && a(1) == 0, a = a(2:end); end
while numel(b) > 1 && b(1) == 0, b = b(2:end); end
nb = numel(b); na = numel(a);
if na == 0 || all(a == 0)
  error('Adytum:InvalidArgument', 'deconv: division by zero polynomial');
end
if nb < na
  q = 0; r = b; return;
end
q = zeros(1, nb - na + 1);
r = b;
for k = 1:(nb - na + 1)
  q(k) = r(k) / a(1);
  for j = 1:na
    r(k + j - 1) = r(k + j - 1) - q(k) * a(j);
  end
end
end
