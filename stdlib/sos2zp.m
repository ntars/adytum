function [z, p, k] = sos2zp(sos, g)
% SOS2ZP  Convert second-order sections to zeros, poles, and gain.
% [z,p,k] = sos2zp(sos,g) collects the roots of each numerator and
% denominator row of sos (each row [b0 b1 b2 a0 a1 a2]) and returns the
% overall zeros z, poles p, and gain k (default g = 1).
if nargin < 2 || isempty(g)
  g = 1;
end
if size(sos, 2) ~= 6
  error('Adytum:InvalidArgument', 'sos2zp: sos must be L-by-6');
end
z = zeros(0, 1);
p = zeros(0, 1);
k = g;
L = size(sos, 1);
for i = 1:L
  br = sos(i, 1:3);
  ar = sos(i, 4:6);
  zr = roots(br);
  pr = roots(ar);
  z = [z; zr(:)];
  p = [p; pr(:)];
  % leading nonzero ratio contributes the gain of this section
  ib = first_nonzero(br);
  ia = first_nonzero(ar);
  if isempty(ia)
    error('Adytum:InvalidArgument', 'sos2zp: zero denominator row');
  end
  if ~isempty(ib)
    k = k * br(ib) / ar(ia);
  end
end
end

function idx = first_nonzero(v)
idx = [];
for j = 1:numel(v)
  if abs(v(j)) > 0
    idx = j;
    return;
  end
end
end
