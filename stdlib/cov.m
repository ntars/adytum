function c = cov(x, y)
% COV  Covariance matrix of columns of x, or cov(x, y) for two vectors.
if nargin >= 2
    xv = x(:);
    yv = y(:);
    n = numel(xv);
    xc = xv - mean(xv);
    yc = yv - mean(yv);
    c = [sum(xc .* xc), sum(xc .* yc); sum(xc .* yc), sum(yc .* yc)] / (n - 1);
    return;
end
if isvector(x)
    x = x(:);
end
n = size(x, 1);
xc = x - repmat(mean(x, 1), n, 1);
c = (xc' * xc) / (n - 1);
end
