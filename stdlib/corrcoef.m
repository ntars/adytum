function r = corrcoef(x)
% Correlation matrix of the columns of x.
c = cov(x);
d = sqrt(diag(c));
r = c ./ (d * d');
end
