function y = exppdf(x, mu)
% EXPPDF  Exponential probability density with mean mu (default 1).
if nargin < 2
    mu = 1;
end
y = zeros(size(x));
for k = 1:numel(x)
    if x(k) >= 0
        y(k) = exp(-x(k) / mu) / mu;
    end
end
end
