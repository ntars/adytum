function y = nbincdf(x, r, p)
% NBINCDF  Negative binomial cumulative distribution.
y = zeros(size(x));
for i = 1:numel(x)
    k = floor(x(i));
    if k < 0
        y(i) = 0;
    else
        y(i) = betainc(p, r, k + 1);
    end
end
end
