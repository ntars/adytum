function y = betacdf(x, a, b)
% BETACDF  Beta cumulative distribution.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0 & x <= 1;
y(pos) = betainc(x(pos), a, b);
y(x > 1) = 1;
end
