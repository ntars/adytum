function y = betapdf(x, a, b)
% BETAPDF  Beta probability density.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0 & x <= 1;
y(pos) = x(pos).^(a - 1) .* (1 - x(pos)).^(b - 1) / beta(a, b);
end
