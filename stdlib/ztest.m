function [h, p, ci, zval] = ztest(x, m, sigma, alpha, tail)
% ZTEST  One-sample z-test.
x = x(:);
if nargin < 4 || isempty(alpha), alpha = 0.05; end
if nargin < 5 || isempty(tail), tail = 'both'; end
n = numel(x);
zval = (mean(x) - m) / (sigma / sqrt(n));
if strcmpi(tail, 'left')
    p = normcdf(zval);
elseif strcmpi(tail, 'right')
    p = 1 - normcdf(zval);
else
    p = 2 * (1 - normcdf(abs(zval)));
end
h = double(p < alpha);
se = sigma / sqrt(n);
if strcmpi(tail, 'left')
    ci = [-Inf, mean(x) + norminv(1 - alpha) * se];
elseif strcmpi(tail, 'right')
    ci = [mean(x) - norminv(1 - alpha) * se, Inf];
else
    zc = norminv(1 - alpha / 2);
    ci = [mean(x) - zc * se, mean(x) + zc * se];
end
end
