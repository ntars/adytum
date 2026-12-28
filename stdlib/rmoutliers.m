function y = rmoutliers(x)
% RMOUTLIERS  Remove outliers detected by isoutlier.
tf = isoutlier(x);
x = x(:);
y = x(~tf);
end
