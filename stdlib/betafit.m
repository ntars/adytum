function [ahat, bhat] = betafit(x)
% BETAFIT  Beta distribution parameter estimates via method of moments.
x = x(:);
m = mean(x);
v = var(x);
c = m * (1 - m) / v - 1;
ahat = m * c;
bhat = (1 - m) * c;
end
