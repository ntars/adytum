function s = trapz(x, y)
% Trapezoidal numerical integration (trapz(y) or trapz(x, y)).
if nargin == 1
  y = x;
  x = 1:numel(y);
end
y = y(:);
x = x(:);
s = sum((x(2:end) - x(1:end-1)) .* (y(2:end) + y(1:end-1)) / 2);
end
