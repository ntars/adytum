function V = vander(x, n)
% VANDER  Vandermonde matrix (columns x.^(n-1) ... x.^0).
if nargin < 2
    n = numel(x);
end
x = x(:);
V = zeros(numel(x), n);
for j = 1:n
    V(:, j) = x .^ (n - j);
end
end
