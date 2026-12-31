function y = logncdf(x, mu, sigma)
% LOGNCDF  Lognormal cumulative distribution.
if nargin < 2, mu = 0; end
if nargin < 3, sigma = 1; end
y = zeros(size(x));
pos = x > 0;
y(pos) = normcdf((log(x(pos)) - mu) / sigma);
end
