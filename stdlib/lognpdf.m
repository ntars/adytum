function y = lognpdf(x, mu, sigma)
% LOGNPDF  Lognormal probability density.
if nargin < 2, mu = 0; end
if nargin < 3, sigma = 1; end
y = zeros(size(x));
pos = x > 0;
y(pos) = exp(-((log(x(pos)) - mu).^2) / (2 * sigma^2)) ./ (x(pos) * sigma * sqrt(2 * pi));
end
