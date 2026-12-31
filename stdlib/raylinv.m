function x = raylinv(p, sigma)
% RAYLINV  Inverse Rayleigh cumulative distribution.
if nargin < 2, sigma = 1; end
x = sigma * sqrt(-2 * log(1 - p));
end
