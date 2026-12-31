function [coeff, latent, explained] = pcacov(V)
% PCACOV  Principal component analysis from a covariance matrix.
[vec, val] = eig(V);
[v, idx] = sort(diag(val), 'descend');
coeff = vec(:, idx);
explained = 100 * v / sum(v);
latent = v;
end
