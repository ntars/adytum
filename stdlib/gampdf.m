function y = gampdf(x, a, b)
% GAMPDF  Gamma probability density (shape a, scale b).
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = (x(pos).^(a - 1) .* exp(-x(pos) / b)) / (b^a * gamma(a));
end
