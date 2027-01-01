function r = xcorr(x, y)
% XCORR  Cross-correlation (or autocorrelation with one input) via convolution.
x = x(:);
if nargin < 2 || isempty(y)
    y = x;
else
    y = y(:);
end
r = conv(x, flipud(y));
end
