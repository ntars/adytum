function y = normcdf(x, mu, sigma)
% NORMCDF  Normal cumulative distribution function (high-accuracy erfc).
if nargin < 3, sigma = 1; end
if nargin < 2, mu = 0; end
z = (x - mu) ./ (sigma * sqrt(2));
y = 0.5 * erfc(-z);
y(x == Inf) = 1;
y(x == -Inf) = 0;
if isscalar(x)
    if x == Inf
        y = 1;
    elseif x == -Inf
        y = 0;
    end
end
end
