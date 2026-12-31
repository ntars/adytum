function y = decimate(x, r)
% DECIMATE  Downsample by factor r (simple decimation).
if nargin < 2, r = 2; end
y = downsample(x, r);
end
