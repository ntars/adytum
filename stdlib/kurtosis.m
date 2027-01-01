function y = kurtosis(x, flag)
% KURTOSIS  Sample excess kurtosis.
%   kurtosis(x)   biased (flag = 1, default)
%   kurtosis(x,0) bias-corrected estimator
if nargin < 2 || isempty(flag), flag = 1; end
x = x(:);
x = x(~isnan(x));
n = numel(x);
m = mean(x);
d = x - m;
m2 = mean(d.^2);
m4 = mean(d.^4);
if m2 == 0
    y = NaN;
    return;
end
g2 = m4 / (m2 * m2) - 3;
if flag == 0
    if n < 4
        y = NaN;
    else
        y = (n - 1) / ((n - 2) * (n - 3)) * ((n + 1) * g2 + 6);
    end
else
    y = g2;
end
end
