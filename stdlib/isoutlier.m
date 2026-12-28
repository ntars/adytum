function tf = isoutlier(x)
% ISOUTLIER  Outliers via 3 scaled MADs from the median.
x = x(:);
m = median(x);
c = 1.4826 * median(abs(x - m));
tf = abs(x - m) > 3 * c;
end
