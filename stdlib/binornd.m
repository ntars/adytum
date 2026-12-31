function k = binornd(n, p, varargin)
% BINORND  Binomial random numbers.
if numel(n) == 1 && numel(p) == 1
    k = sum(rand(1, n) < p);
else
    k = zeros(size(n));
    for i = 1:numel(k)
        k(i) = sum(rand(1, n(i)) < p(i));
    end
end
end
