function r = corr(x, y)
% CORR  Pearson correlation coefficient of two vectors.
x = x(:) - mean(x(:));
y = y(:) - mean(y(:));
r = sum(x .* y) / sqrt(sum(x .* x) * sum(y .* y));
end
