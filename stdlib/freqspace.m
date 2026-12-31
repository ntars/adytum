function [f1, f2] = freqspace(n)
% FREQSPACE  Frequency spacing for filter design.
if nargin < 1, n = 256; end
f = linspace(-1, 1, n);
if nargout < 2
    f1 = f;
else
    [f1, f2] = meshgrid(f, f);
end
end
