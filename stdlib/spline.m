function out = spline(x, y, xi)
% SPLINE  Cubic spline interpolation or piecewise polynomial (pp) form.
x = x(:)';
y = y(:)';
n = numel(x);
if n < 2
    error('Adytum:InvalidArgument', 'spline: need at least two data points');
end
if n == 2
    m = (y(2) - y(1)) / (x(2) - x(1));
    if nargin < 3
        out = struct('breaks', x, 'coefs', [0 m y(1)], 'pieces', 1, 'order', 2, 'dim', 1);
        return;
    end
    out = interp1(x, y, xi);
    return;
end
h = diff(x);
A = zeros(n, n);
b = zeros(n, 1);
if n == 3
    M = (2 / (h(1) + h(2))) * ((y(3) - y(2)) / h(2) - (y(2) - y(1)) / h(1));
    M = [M; M; M];
else
    A(1, 1) = h(2);
    A(1, 2) = -(h(1) + h(2));
    A(1, 3) = h(1);
    b(1) = 0;
    for i = 2:n - 1
        A(i, i - 1) = h(i - 1);
        A(i, i) = 2 * (h(i - 1) + h(i));
        A(i, i + 1) = h(i);
        b(i) = 6 * ((y(i + 1) - y(i)) / h(i) - (y(i) - y(i - 1)) / h(i - 1));
    end
    A(n, n - 2) = -h(n - 1);
    A(n, n - 1) = h(n - 1) + h(n - 2);
    A(n, n) = -h(n - 2);
    b(n) = 0;
    M = A \ b;
end
coefs = zeros(n - 1, 4);
for i = 1:n - 1
    hi = x(i + 1) - x(i);
    a = (M(i + 1) - M(i)) / (6 * hi);
    bb = M(i) / 2;
    c = (y(i + 1) - y(i)) / hi - hi * (2 * M(i) + M(i + 1)) / 6;
    d = y(i);
    coefs(i, :) = [a bb c d];
end
pp = struct('breaks', x, 'coefs', coefs, 'pieces', n - 1, 'order', 4, 'dim', 1);
if nargin < 3
    out = pp;
    return;
end
out = ppval(pp, xi);
end
