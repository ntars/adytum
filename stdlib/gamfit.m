function [ahat, bhat] = gamfit(x)
% GAMFIT  Gamma distribution moment estimates (shape, scale).
x = x(:);
m = mean(x);
v = var(x);
ahat = m^2 / v;
bhat = v / m;
end
