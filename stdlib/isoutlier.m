function tf = isoutlier(x)
% ISOUTLIER  Outliers via 3 scaled MADs from the median.
if isvector(x)
    tf = reshape(isoutlier_vec(x(:)), size(x));
else
    tf = false(size(x));
    for c = 1:size(x, 2)
        tf(:, c) = isoutlier_vec(x(:, c));
    end
end
end

function tf = isoutlier_vec(x)
m = median(x);
c = 1.4826 * median(abs(x - m));
tf = abs(x - m) > 3 * c;
end
