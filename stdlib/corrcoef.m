function r = corrcoef(x, y)
% CORRCOEF  Correlation matrix of columns of x, or corrcoef(x, y).
if nargin >= 2
    c = cov(x, y);
else
    c = cov(x);
end
d = sqrt(diag(c));
r = c ./ (d * d');
end
