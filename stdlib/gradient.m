function g = gradient(y, h)
% Central-difference gradient of a vector (unit spacing by default).
if nargin < 2
  h = 1;
end
n = numel(y);
g = zeros(size(y));
if n == 1
  return;
end
for k = 2:n-1
  g(k) = (y(k+1) - y(k-1)) / (2 * h);
end
g(1) = (y(2) - y(1)) / h;
g(n) = (y(n) - y(n-1)) / h;
end
