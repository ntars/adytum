function X = idwt2(cA, cH, cV, cD, wname)
% IDWT2  Inverse 2-D Haar wavelet transform.
if nargin < 5 || isempty(wname), wname = 'haar'; end
[m, n] = size(cA);
X = zeros(2 * m, 2 * n);
X(1:2:end, 1:2:end) = (cA + cH + cV + cD) / 2;
X(1:2:end, 2:2:end) = (cA - cH + cV - cD) / 2;
X(2:2:end, 1:2:end) = (cA + cH - cV - cD) / 2;
X(2:2:end, 2:2:end) = (cA - cH - cV + cD) / 2;
end
