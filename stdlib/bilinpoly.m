function q = bilinpoly(p, nd)
% BILINPOLY  Substitute s = (1 - z^-1)/(1 + z^-1) into a polynomial in s,
% homogenised to degree nd in z^-1 (multiplies by (1 + z^-1)^(nd - deg p)).
if nargin < 2
  nd = numel(p) - 1;
end
q = zeros(1, nd + 1);
for k = 0:(numel(p) - 1)
  ck = p(end - k);
  if ck == 0
    continue;
  end
  left = [1];
  for i = 1:k
    left = conv(left, [1 -1]);
  end
  right = [1];
  for i = 1:(nd - k)
    right = conv(right, [1 1]);
  end
  q = q + ck * conv(left, right);
end
end
