function [counts, binloc] = imhist(I, n)
% IMHIST  Image histogram counts and bin locations.
if nargin < 2 || isempty(n), n = 256; end
v = double(I(:));
lo = min(v); hi = max(v);
if isempty(v)
    counts = zeros(n, 1); binloc = zeros(n, 1); return;
end
if hi == lo, hi = lo + 1; end
e = linspace(lo, hi, n + 1);
counts = zeros(n, 1);
for k = 1:numel(v)
    b = floor((v(k) - lo) / (hi - lo) * n) + 1;
    if b < 1, b = 1; end
    if b > n, b = n; end
    counts(b) = counts(b) + 1;
end
binloc = (e(1:n) + e(2:n+1))' / 2;
end
