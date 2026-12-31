function [cA, cH, cV, cD] = dwt2(X, wname)
% DWT2  One-level 2-D Haar discrete wavelet transform.
if nargin < 2 || isempty(wname), wname = 'haar'; end
X = double(X);
x00 = X(1:2:end, 1:2:end);
x01 = X(1:2:end, 2:2:end);
x10 = X(2:2:end, 1:2:end);
x11 = X(2:2:end, 2:2:end);
cA = (x00 + x01 + x10 + x11) / 2;
cH = (x00 - x01 + x10 - x11) / 2;
cV = (x00 + x01 - x10 - x11) / 2;
cD = (x00 - x01 - x10 + x11) / 2;
end
