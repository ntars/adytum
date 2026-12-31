function [ahat, bhat] = unifit(x)
% UNIFIT  Uniform distribution endpoint estimates.
x = x(:);
ahat = min(x);
bhat = max(x);
end
