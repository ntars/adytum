function y = mvnpdf(X, mu, Sigma)
% MVNPDF  Multivariate normal probability density.
if isvector(X), X = X(:).'; end
[m, p] = size(X);
if nargin < 2 || isempty(mu), mu = zeros(1, p); end
mu = mu(:).';
if nargin < 3 || isempty(Sigma), Sigma = eye(p); end
dS = det(Sigma);
iS = inv(Sigma);
y = zeros(m, 1);
for i = 1:m
    d = X(i, :) - mu;
    q = d * iS * d.';
    y(i) = exp(-0.5 * q) / sqrt((2 * pi)^p * dS);
end
end
