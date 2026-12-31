function [cA, cD] = dwt(x, wname)
% DWT  One-level Haar discrete wavelet transform.
if nargin < 2 || isempty(wname), wname = 'haar'; end
x = x(:);
n = numel(x);
if mod(n, 2) ~= 0
    x = [x; x(end)];
    n = n + 1;
end
a = x(1:2:end);
b = x(2:2:end);
cA = (a + b) / sqrt(2);
cD = (a - b) / sqrt(2);
end
