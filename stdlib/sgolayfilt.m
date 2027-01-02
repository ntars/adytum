function y = sgolayfilt(x, order, framelen)
% SGOLAYFILT  Savitzky-Golay smoothing filter.
if nargin < 2, order = 2; end
if nargin < 3, framelen = 5; end
was_row = size(x, 1) == 1 && size(x, 2) > 1;
x = x(:);
n = numel(x);
y = zeros(n, 1);
half = floor(framelen / 2);
for i = 1:n
    lo = max(1, i - half);
    hi = min(n, i + half);
    t = (lo:hi)' - i;
    p = polyfit(t, x(lo:hi), min(order, numel(t) - 1));
    y(i) = polyval(p, 0);
end
if was_row
    y = y';
end
end
