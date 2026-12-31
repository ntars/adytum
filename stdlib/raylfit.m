function sigmahat = raylfit(x)
% RAYLFIT  Rayleigh distribution scale estimate (MLE).
x = x(:);
sigmahat = sqrt(mean(x.^2) / 2);
end
