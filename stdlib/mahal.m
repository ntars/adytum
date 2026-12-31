function d = mahal(X, Y)
% MAHAL  Mahalanobis distance from rows of X to sample Y.
if nargin < 2, Y = X; end
mu = mean(Y, 1);
C = cov(Y);
iC = pinv(C);
n = size(X, 1);
d = zeros(n, 1);
for i = 1:n
    z = X(i, :) - mu;
    d(i) = sqrt(z * iC * z.');
end
end
