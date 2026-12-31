function [phat, pci] = binofit(x, n, alpha)
% BINOFIT  Binomial probability estimate and confidence interval.
if nargin < 3 || isempty(alpha), alpha = 0.05; end
phat = x / n;
if nargout > 1
    se = sqrt(phat * (1 - phat) / n);
    z = norminv(1 - alpha / 2);
    pci = [max(0, phat - z * se), min(1, phat + z * se)];
end
end
