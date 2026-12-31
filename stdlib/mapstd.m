function Y = mapstd(X, ymean, ystd)
% MAPSTD  Standardize values to zero mean and unit std (or given mean/std).
if nargin < 2 || isempty(ymean), ymean = 0; end
if nargin < 3 || isempty(ystd), ystd = 1; end
m = mean(X(:)); s = std(X(:));
if s == 0
    Y = ymean * ones(size(X));
else
    Y = (X - m) / s * ystd + ymean;
end
end
