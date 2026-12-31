function r = wblrnd(a, b)
% WBLRND  Weibull random numbers (scale a, shape b).
if nargin < 1, a = 1; end
if nargin < 2, b = 1; end
r = a * (-log(rand))^(1 / b);
end
