function b = regress(y, X)
% REGRESS  Multiple linear regression coefficients: solves X*b = y.
y = y(:);
b = X \ y;
end
