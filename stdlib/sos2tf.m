function [b, a] = sos2tf(sos, g)
% SOS2TF  Convert second-order sections to a transfer function.
% [b,a] = sos2tf(sos,g) multiplies the rows of the L-by-6 matrix sos,
% where each row is [b0 b1 b2 a0 a1 a2], and scales the numerator by g
% (default 1). Trailing zero coefficients are trimmed.
if nargin < 2 || isempty(g)
  g = 1;
end
if size(sos, 2) ~= 6
  error('Adytum:InvalidArgument', 'sos2tf: sos must be L-by-6');
end
b = 1;
a = 1;
L = size(sos, 1);
for i = 1:L
  b = conv(b, sos(i, 1:3));
  a = conv(a, sos(i, 4:6));
end
b = g * b;
b = trim_trail(b);
a = trim_trail(a);
end

function v = trim_trail(v)
v = v(:).';
while numel(v) > 1 && abs(v(end)) == 0
  v = v(1:end - 1);
end
end
