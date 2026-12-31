function [h, p, ci, stats] = ttest(x, m, alpha, tail)
% TTEST  One-sample t-test of the mean against m (default 0).
if nargin < 2 || isempty(m), m = 0; end
if nargin < 3 || isempty(alpha), alpha = 0.05; end
if nargin < 4 || isempty(tail), tail = 'both'; end
x = x(~isnan(x));
n = numel(x);
sd = std(x);
se = sd / sqrt(n);
t = (mean(x) - m) / se;
df = n - 1;
if strcmpi(char(tail), 'both')
    p = 2 * (1 - tcdf(abs(t), df));
elseif strcmpi(char(tail), 'right')
    p = 1 - tcdf(t, df);
else
    p = tcdf(t, df);
end
h = double(p < alpha);
tcrit = tinv(1 - alpha / 2, df);
ci = [mean(x) - tcrit * se, mean(x) + tcrit * se];
stats = struct('tstat', t, 'df', df, 'sd', sd);
end
