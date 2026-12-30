function p = poly(r)
% POLY  Polynomial with the given roots (vector) or characteristic polynomial
% of a square matrix (Hessenberg recurrence, leading coefficient 1).
if size(r, 1) > 1 && size(r, 2) > 1
  p = charpoly(r);
  return;
end
r = r(:);
p = 1;
for k = 1:numel(r)
  p = conv(p, [1, -r(k)]);
end
end
