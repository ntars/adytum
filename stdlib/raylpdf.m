function y = raylpdf(x, sigma)
% RAYLPDF  Rayleigh probability density.
if nargin < 2, sigma = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = (x(pos) / sigma^2) .* exp(-(x(pos).^2) / (2 * sigma^2));
end
