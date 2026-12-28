function x = expinv(p, mu)
% EXPINV  Inverse exponential CDF.
if nargin < 2
    mu = 1;
end
x = -mu * log(1 - p);
end
