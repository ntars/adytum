function y = diric(x, n)
% DIRIC  Dirichlet function (periodic sinc) of order n.
% For odd n: sin(n*x/2) ./ (n*sin(x/2)); for even n:
% sin(n*x/2) ./ (n*tan(x/2)). Removable singularities at x = 2*pi*k
% evaluate to 1.
if nargin < 2
    error('Adytum:InvalidArgument', 'diric: two inputs x and n are required');
end
if ~isscalar(n) || n <= 0 || n ~= fix(n)
    error('Adytum:InvalidArgument', 'diric: n must be a positive integer');
end
xd = double(x);
y = zeros(size(xd));
if mod(n, 2) == 1
    den = n * sin(xd / 2);
else
    den = n * tan(xd / 2);
end
num = sin(n * xd / 2);
small = abs(den) < 1e-12;
y(~small) = num(~small) ./ den(~small);
% At x = 2*pi*k both numerator and denominator vanish; the limit is 1.
z = small & abs(sin(xd / 2)) < 1e-12;
y(z) = 1;
end
