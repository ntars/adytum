function [q, r] = deconv(b, a)
% DECONV  Polynomial division: b = conv(a, q) + r.
b = b(:)'; a = a(:)';
% Trim leading zeros.
while numel(a) > 1 && a(1) == 0, a = a(2:end); end
while numel(b) > 1 && b(1) == 0, b = b(2:end); end
nb = numel(b); na = numel(a);
if na == 0 || all(a == 0)
  error('deconv: division by zero polynomial');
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
% Remainder is the trailing part after the quotient length.
if na > 1
  r = r(nb - na + 2:end);
else
  r = 0;
end
% Trim trailing zeros of remainder to length < na.
if numel(r) > na - 1
  r = r(1:max(1, na - 1));
end
if na == 1
  r = 0;
end
end
