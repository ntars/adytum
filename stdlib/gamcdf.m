function y = gamcdf(x, a, b)
% GAMCDF  Gamma cumulative distribution.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = gammainc(x(pos) / b, a);
end
