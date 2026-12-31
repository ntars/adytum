function x = wblinv(p, a, b)
% WBLINV  Inverse Weibull cumulative distribution.
if nargin < 2, a = 1; end
if nargin < 3, b = 1; end
x = a * (-log(1 - p)).^(1 / b);
end
