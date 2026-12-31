function r = raylrnd(sigma)
% RAYLRND  Rayleigh random numbers.
if nargin < 1, sigma = 1; end
r = sigma * sqrt(-2 * log(rand));
end
