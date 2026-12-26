function y = normcdf(x, mu, sigma)
% NORMCDF  Normal cumulative distribution function (A&S erf approximation).
if nargin < 3, sigma = 1; end
if nargin < 2, mu = 0; end
z = (x - mu) ./ (sigma * sqrt(2));
t = 1 ./ (1 + 0.3275911 * abs(z));
erfv = 1 - (((((1.061405429 .* t - 1.453152027) .* t) + 1.421413741) .* t - 0.284496736) .* t + 0.254829592) .* t .* exp(-z.^2);
y = 0.5 * (1 + sign(z) .* erfv);
end
