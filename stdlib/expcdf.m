function p = expcdf(x, mu)
% EXPCDF  Exponential cumulative distribution with mean mu (default 1).
if nargin < 2
    mu = 1;
end
p = zeros(size(x));
for k = 1:numel(x)
    if x(k) >= 0
        p(k) = 1 - exp(-x(k) / mu);
    end
end
end
