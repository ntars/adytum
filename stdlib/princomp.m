function [coeff, score, latent, tsquared, explained] = princomp(x)
% PRINCOMP  Legacy alias for pca.
[coeff, score, latent] = pca(x);
explained = 100 * latent / sum(latent);
tsquared = sum(score.^2, 2);
end
