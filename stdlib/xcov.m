function c = xcov(x, y, scaleopt)
% XCOV  Cross-covariance sequence (xcorr of mean-removed signals).
if nargin < 2
    y = x;
end
if nargin < 3
    scaleopt = 'none';
end
c = xcorr(x - mean(x), y - mean(y));
end
