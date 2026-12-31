function d = eigs(A, k, sigma)
% EIGS  Select k eigenvalues by magnitude (full eig fallback).
if nargin < 2, k = 6; end
v = eig(A);
[sv, idx] = sort(abs(v), 'descend');
v = v(idx);
k = min(k, numel(v));
d = v(1:k);
end
