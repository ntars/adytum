[c, s, l] = pca([1 2; 3 4; 5 7]);
m = fitlm([1; 2; 3], [2; 4; 6]);
h = hilbert([1 2 3 4]);
xc = xcorr([1 2 3], [1 1]);
result = [size(c, 1), size(s, 2), m.Coefficients.Estimate(2), besselj(0, 0), besselj(1, 0), size(h, 1), numel(xc)];
