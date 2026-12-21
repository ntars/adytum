function c = cov(x)
% Covariance matrix of the columns of x (or variance of a vector).
if isvector(x)
  x = x(:);
end
n = size(x, 1);
xc = x - repmat(mean(x, 1), n, 1);
c = (xc' * xc) / (n - 1);
end
