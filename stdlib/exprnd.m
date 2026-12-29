function r = exprnd(mu)
% EXPRND  Exponential random numbers with mean mu.
if nargin < 1
  mu = 1;
end
r = -mu .* log(1 - rand(size(mu)));
end
