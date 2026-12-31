function [X, map] = gray2ind(I, n)
% GRAY2IND  Convert grayscale image to indexed image.
if nargin < 2 || isempty(n), n = 64; end
A = double(I);
mx = max(A(:));
if mx <= 1
    s = A * (n - 1);
else
    s = A / 255 * (n - 1);
end
X = round(s);
X = min(max(X, 0), n - 1);
g = (0:n-1)' / max(1, n - 1);
map = [g, g, g];
end
