function X = mvnrnd(mu, Sigma, n)
% MVNRND  Multivariate normal random samples.
if nargin < 3 || isempty(n), n = 1; end
mu = mu(:).';
p = numel(mu);
if nargin < 2 || isempty(Sigma), Sigma = eye(p); end
R = chol(Sigma);
Z = randn(n, p);
X = Z * R + repmat(mu, n, 1);
end
