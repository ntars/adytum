function y = raylcdf(x, sigma)
% RAYLCDF  Rayleigh cumulative distribution.
if nargin < 2, sigma = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = 1 - exp(-(x(pos).^2) / (2 * sigma^2));
end
