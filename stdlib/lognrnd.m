function r = lognrnd(mu, sigma)
% LOGNRND  Lognormal random numbers.
if nargin < 1, mu = 0; end
if nargin < 2, sigma = 1; end
r = exp(normrnd(mu, sigma));
end
