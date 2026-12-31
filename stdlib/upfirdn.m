function y = upfirdn(x, h, p, q)
% UPFIRDN  Upsample, FIR filter, then downsample.
if nargin < 3 || isempty(p), p = 1; end
if nargin < 4 || isempty(q), q = 1; end
xu = upsample(x, p);
yc = conv(xu(:), h(:));
y = yc(1:q:end);
end
