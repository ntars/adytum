function S = spalloc(m, n, nzmax)
% SPALLOC  Allocate a sparse m x n zero matrix.
if nargin < 2, n = m; end
S = sparse(zeros(m, n));
end
