function S = sprandsym(n, density)
% SPRANDSYM  Symmetric sparse random matrix with density.
if nargin < 2
    density = 0.1;
end
A = rand(n, n) .* (rand(n, n) < density);
A = (A + A.') / 2;
S = sparse(A);
end
