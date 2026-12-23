function z = cumtrapz(x, y)
% Cumulative trapezoidal integration, preserving y's shape.
if nargin == 1
  y = x;
  x = 1:numel(y);
end
sz = size(y);
y = y(:);
x = x(:);
z = zeros(size(y));
for k = 2:numel(y)
  z(k) = z(k-1) + (x(k) - x(k-1)) * (y(k) + y(k-1)) / 2;
end
z = reshape(z, sz);
end
