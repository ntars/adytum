function y = kurtosis(x)
% KURTOSIS  Sample excess kurtosis (fourth standardized moment - 3).
    x = x(:);
    n = numel(x);
    m = mean(x);
    s = std(x);
    y = sum((x - m).^4) / (n * s^4) - 3;
end
