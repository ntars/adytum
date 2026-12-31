function y = wblcdf(x, a, b)
% WBLCDF  Weibull cumulative distribution.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = 1 - exp(-(x(pos) / a).^b);
end
