function p = poisscdf(k, lam)
% POISSCDF  Poisson cumulative distribution function.
p = zeros(size(k));
for j = 1:numel(k)
    s = 0;
    for i = 0:floor(k(j))
        s = s + poisspdf(i, lam);
    end
    p(j) = s;
end
end
