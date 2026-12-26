function y = skewness(x)
% SKEWNESS  Sample skewness (third standardized moment).
    x = x(:);
    n = numel(x);
    m = mean(x);
    s = std(x);
    y = sum((x - m).^3) / (n * s^3);
end
