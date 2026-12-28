function y = randsample(n, k)
% RANDSAMPLE  Random sample without replacement from 1:n or from a vector.
if nargin < 2
    k = 1;
end
if numel(n) == 1
    pool = 1:n;
else
    pool = n(:)';
end
m = numel(pool);
idx = randperm(m);
y = pool(idx(1:k));
end
