function p = polyfit(x, y, n)
% POLYFIT  Least-squares polynomial fit (descending powers).
x = x(:); y = y(:);
m = size(x, 1);
V = zeros(m, n + 1);
for k = 0:n
  V(:, n - k + 1) = x .^ k;
end
p = (V \ y)';
end
