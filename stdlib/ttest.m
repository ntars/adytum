function [h, p] = ttest(x, m)
% TTEST  One-sample t-test of the mean against m (default 0).
if nargin < 2
    m = 0;
end
x = x(~isnan(x));
n = numel(x);
t = (mean(x) - m) / (std(x) / sqrt(n));
df = n - 1;
p = 2 * (1 - tcdf(abs(t), df));
h = double(p < 0.05);
end
