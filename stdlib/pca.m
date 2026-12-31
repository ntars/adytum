function [coeff, score, latent] = pca(X)
% PCA  Principal component analysis via SVD of centred data.
n = size(X, 1);
Xc = X - repmat(mean(X, 1), n, 1);
[U, S, V] = svd(Xc, 'econ');
coeff = V;
score = U .* (diag(S))';
latent = diag(S) .^ 2 / (n - 1);
end
