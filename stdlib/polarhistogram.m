function h = polarhistogram(theta, nbins)
% POLARHISTOGRAM  Polar histogram (delegates to rose).
if nargin < 2, nbins = 20; end
h = rose(theta, nbins);
end
