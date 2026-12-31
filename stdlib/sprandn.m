function S = sprandn(m, n, density)
% SPRANDN  Sparse normally distributed random matrix.
if nargin < 3
    density = 0.1;
end
A = randn(m, n) .* (rand(m, n) < density);
S = sparse(A);
end
