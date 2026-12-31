function x = idwt(cA, cD, wname)
% IDWT  Inverse one-level Haar discrete wavelet transform.
if nargin < 3 || isempty(wname), wname = 'haar'; end
cA = cA(:); cD = cD(:);
n = numel(cA);
x = zeros(2 * n, 1);
x(1:2:end) = (cA + cD) / sqrt(2);
x(2:2:end) = (cA - cD) / sqrt(2);
end
