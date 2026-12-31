function [h, p, ci, stat] = vartest(x, v, alpha, tail)
% VARTEST  One-sample chi-square variance test.
x = x(:);
if nargin < 3 || isempty(alpha), alpha = 0.05; end
if nargin < 4 || isempty(tail), tail = 'both'; end
n = numel(x);
df = n - 1;
stat = df * var(x) / v;
if strcmpi(tail, 'left')
    p = chi2cdf(stat, df);
elseif strcmpi(tail, 'right')
    p = 1 - chi2cdf(stat, df);
else
    p = 2 * min(chi2cdf(stat, df), 1 - chi2cdf(stat, df));
end
h = double(p < alpha);
ci = [df * var(x) / chi2inv(1 - alpha / 2, df), df * var(x) / chi2inv(alpha / 2, df)];
end
