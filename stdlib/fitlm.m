function mdl = fitlm(X, y)
% FITLM  Ordinary least squares linear model with an intercept.
% Returns a struct with Coefficients.Estimate/SE/tStat/pValue,
% Rsquared.Ordinary/Adjusted, SSE, SSR, SST, MSE, RMSE, Residuals, Fitted.
if isvector(X)
    X = X(:);
end
n = size(X, 1);
p = size(X, 2) + 1;
A = [ones(n, 1), X];
yv = y(:);
beta = A \ yv;
resid = yv - A * beta;
sse = sum(resid .^ 2);
sst = sum((yv - mean(yv)) .^ 2);
ssr = sst - sse;
mse = sse / (n - p);
rmse = sqrt(mse);
if mse > 0
    covb = mse * inv(A' * A);
    se = sqrt(diag(covb));
else
    se = zeros(p, 1);
end
tstat = beta ./ se;
pval = 2 * (1 - tcdf(abs(tstat), n - p));
r2 = 1 - sse / sst;
adj = 1 - (sse / (n - p)) / (sst / (n - 1));
coef = struct('Estimate', beta, 'SE', se, 'tStat', tstat, 'pValue', pval);
rsq = struct('Ordinary', r2, 'Adjusted', adj);
mdl = struct('Coefficients', coef, 'Rsquared', rsq, 'SSE', sse, ...
    'SSR', ssr, 'SST', sst, 'MSE', mse, 'RMSE', rmse, ...
    'NumObservations', n, 'Residuals', resid, 'Fitted', A * beta);
end
