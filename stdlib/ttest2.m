function [h, p] = ttest2(x, y)
% TTEST2  Two-sample t-test (equal variances assumed).
x = x(~isnan(x));
y = y(~isnan(y));
n1 = numel(x);
n2 = numel(y);
sp2 = ((n1 - 1) * var(x) + (n2 - 1) * var(y)) / (n1 + n2 - 2);
t = (mean(x) - mean(y)) / sqrt(sp2 * (1 / n1 + 1 / n2));
df = n1 + n2 - 2;
p = 2 * (1 - tcdf(abs(t), df));
h = double(p < 0.05);
end
