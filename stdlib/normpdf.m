function y = normpdf(x, mu, sigma)
if nargin < 3, sigma = 1; end
if nargin < 2, mu = 0; end
y = exp(-0.5 * ((x - mu) / sigma).^2) / (sigma * sqrt(2*pi));
end
