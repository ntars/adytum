function B = imgaussfilt(A, sigma)
% IMGAUSSFILT  2-D Gaussian smoothing filter.
if nargin < 2, sigma = 0.5; end
r = max(1, ceil(3 * sigma));
[x, y] = meshgrid(-r:r, -r:r);
G = exp(-(x.^2 + y.^2) ./ (2 * sigma^2));
G = G / sum(G(:));
B = filter2(G, A);
end
