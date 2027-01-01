function x = gaminv(p, a, b)
% GAMINV  Inverse gamma cumulative distribution.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
x = b * gammaincinv(p, a);
end
