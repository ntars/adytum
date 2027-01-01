function y = rmoutliers(x)
% RMOUTLIERS  Remove outliers detected by isoutlier.
tf = isoutlier(x);
if isvector(x)
    keep = ~tf(:);
    if isrow(x)
        y = reshape(x(keep), 1, sum(keep));
    else
        y = reshape(x(keep), sum(keep), 1);
    end
    return;
end
keep = true(size(x, 1), 1);
for r = 1:size(x, 1)
    if any(tf(r, :))
        keep(r) = false;
    end
end
y = x(keep, :);
end
