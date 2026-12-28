function p = fcdf(x, d1, d2)
% FCDF  F cumulative distribution function.
p = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv <= 0
        p(k) = 0;
    else
        p(k) = betainc(d1 * xv / (d1 * xv + d2), d1 / 2, d2 / 2);
    end
end
end
