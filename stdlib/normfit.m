function [muhat, sigmahat, muci, sigmaci] = normfit(x, alpha)
% NORMFIT  Normal distribution parameter estimates.
x = x(:);
if nargin < 2 || isempty(alpha), alpha = 0.05; end
n = numel(x);
muhat = mean(x);
sigmahat = std(x);
if nargout > 2
    se = sigmahat / sqrt(n);
    hw = tinv(1 - alpha / 2, n - 1) * se;
    muci = [muhat - hw, muhat + hw];
end
if nargout > 3
    lo = sqrt((n - 1) * sigmahat^2 / chi2inv(1 - alpha / 2, n - 1));
    hi = sqrt((n - 1) * sigmahat^2 / chi2inv(alpha / 2, n - 1));
    sigmaci = [lo, hi];
end
end
