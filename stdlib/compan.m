function A = compan(p)
% COMPAN  Companion matrix of polynomial coefficients p.
p = p(:)';
n = numel(p);
c = p / p(1);
A = zeros(n - 1, n - 1);
A(1, :) = -c(2:n);
for i = 2:n - 1
    A(i, i - 1) = 1;
end
end
