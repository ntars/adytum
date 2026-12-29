function r = xcorr(x, y)
% XCORR  Cross-correlation of two real vectors via convolution.
x = x(:);
y = y(:);
r = conv(x, flipud(y));
end
