function S = sprand(m, n, density)
% SPRAND  Sparse uniformly distributed random matrix.
if nargin == 1
    n = m;
end
if nargin < 3
    density = 0.1;
end
if nargin == 3 && numel(m) > 1
    density = n;
    n = m;
    m = 0;
end
A = rand(m, n) .* (rand(m, n) < density);
S = sparse(A);
end
