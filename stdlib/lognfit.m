function [muhat, sigmahat, muci, sigmaci] = lognfit(x, alpha)
% LOGNFIT  Lognormal distribution parameter estimates.
% The lognormal parameters equal the normal fit of log(x).
if nargin < 2 || isempty(alpha)
    alpha = 0.05;
end
xd = double(x(:));
if any(xd <= 0)
    error('Adytum:InvalidArgument', 'lognfit: all observations must be positive');
end
lx = log(xd);
if nargout <= 2
    [muhat, sigmahat] = normfit(lx, alpha);
elseif nargout == 3
    [muhat, sigmahat, muci] = normfit(lx, alpha);
else
    [muhat, sigmahat, muci, sigmaci] = normfit(lx, alpha);
end
end
