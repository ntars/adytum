function p = chi2cdf(x, v)
% CHI2CDF  Chi-square cumulative distribution function.
p = zeros(size(x));
for k = 1:numel(x)
    p(k) = gammainc(x(k) / 2, v / 2);
end
end
