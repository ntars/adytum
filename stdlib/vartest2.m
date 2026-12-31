function [h, p, ci, stat] = vartest2(x, y, alpha, tail)
% VARTEST2  Two-sample F-test for equal variances.
x = x(:); y = y(:);
if nargin < 3 || isempty(alpha), alpha = 0.05; end
if nargin < 4 || isempty(tail), tail = 'both'; end
df1 = numel(x) - 1;
df2 = numel(y) - 1;
stat = var(x) / var(y);
if strcmpi(tail, 'left')
    p = fcdf(stat, df1, df2);
elseif strcmpi(tail, 'right')
    p = 1 - fcdf(stat, df1, df2);
else
    p = 2 * min(fcdf(stat, df1, df2), 1 - fcdf(stat, df1, df2));
end
h = double(p < alpha);
ci = [stat / finv(1 - alpha / 2, df1, df2), stat * finv(1 - alpha / 2, df2, df1)];
end
