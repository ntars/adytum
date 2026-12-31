function y = wblpdf(x, a, b)
% WBLPDF  Weibull probability density (scale a, shape b).
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
y = zeros(size(x));
pos = x >= 0;
y(pos) = (b / a) .* (x(pos) / a).^(b - 1) .* exp(-(x(pos) / a).^b);
end
