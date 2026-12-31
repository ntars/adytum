function y = filloutliers(x, fillval)
% FILLOUTLIERS  Replace outliers (3 scaled MAD) with scalar fill value.
x = x(:);
tf = isoutlier(x);
y = x;
if ischar(fillval) || isstring(fillval)
    fillval = median(x);
end
y(tf) = fillval;
end
