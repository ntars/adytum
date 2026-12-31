function y = movrange(x, k)
% MOVRANGE  Moving max minus min.
x = x(:);
if nargin < 2 || isempty(k), k = 3; end
n = numel(x);
y = zeros(size(x));
half = floor(k / 2);
for i = 1:n
    lo = max(1, i - half);
    hi = min(n, i + half);
    w = x(lo:hi);
    y(i) = max(w) - min(w);
end
end
