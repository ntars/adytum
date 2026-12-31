function S = spones(S0)
% SPONES  Sparse matrix with ones at nonzero positions of S0.
S = sparse(double(S0 ~= 0));
end
