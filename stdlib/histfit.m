function h = histfit(x, nbins, dist)
% HISTFIT  Histogram of data plus a fitted normal density curve.
%   h = histfit(x) returns handles to the histogram and the fitted line.
x = double(x(:));
if nargin < 2 || isempty(nbins)
    nbins = max(1, ceil(sqrt(numel(x))));
end
if nargin < 3 || isempty(dist)
    dist = 'normal';
end
if ~strcmpi(dist, 'normal')
    error('Adytum:InvalidArgument', 'histfit: only the normal distribution is supported');
end
h1 = histogram(x, nbins);
mu = mean(x);
sd = std(x);
if ~(sd > 0)
    sd = 1;
end
lo = min(x);
hi = max(x);
if ~(hi > lo)
    lo = lo - 1;
    hi = hi + 1;
end
xs = linspace(lo, hi, 100);
ys = exp(-0.5 * ((xs - mu) / sd) .^ 2) / (sd * sqrt(2 * pi));
scale = numel(x) * (hi - lo) / nbins;
h2 = plot(xs, ys * scale);
h = h1;
h(2) = h2;
end
