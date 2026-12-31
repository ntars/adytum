function [h, p, ci, stats] = ttest2(x, y, alpha, tail)
% TTEST2  Two-sample t-test (equal variances assumed).
if nargin < 3 || isempty(alpha), alpha = 0.05; end
if nargin < 4 || isempty(tail), tail = 'both'; end
x = x(~isnan(x));
y = y(~isnan(y));
n1 = numel(x);
n2 = numel(y);
sp2 = ((n1 - 1) * var(x) + (n2 - 1) * var(y)) / (n1 + n2 - 2);
se = sqrt(sp2 * (1 / n1 + 1 / n2));
t = (mean(x) - mean(y)) / se;
df = n1 + n2 - 2;
if strcmpi(char(tail), 'both')
    p = 2 * (1 - tcdf(abs(t), df));
elseif strcmpi(char(tail), 'right')
    p = 1 - tcdf(t, df);
else
    p = tcdf(t, df);
end
h = double(p < alpha);
tcrit = tinv(1 - alpha / 2, df);
d = mean(x) - mean(y);
ci = [d - tcrit * se, d + tcrit * se];
stats = struct('tstat', t, 'df', df, 'sd', sqrt(sp2));
end
