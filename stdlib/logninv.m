function x = logninv(p, mu, sigma)
% LOGNINV  Inverse lognormal cumulative distribution.
if nargin < 2, mu = 0; end
if nargin < 3, sigma = 1; end
x = exp(mu + sigma * norminv(p));
end
