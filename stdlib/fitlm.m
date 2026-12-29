function mdl = fitlm(X, y)
% FITLM  Ordinary least squares linear model with an intercept.
n = size(X, 1);
A = [ones(n, 1) X];
beta = A \ y(:);
resid = y(:) - A * beta;
sse = sum(resid .^ 2);
sst = sum((y(:) - mean(y(:))) .^ 2);
mdl = struct('Coefficients', beta', 'RSquared', 1 - sse / sst, 'SSE', sse);
end
