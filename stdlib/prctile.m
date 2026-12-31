function y = prctile(x, p)
% PRCTILE  Percentiles of a data vector or along columns of a matrix.
%   y = prctile(x, p)   percentile(s) at p in [0, 100].
y = quantile(x, p / 100);
if isvector(x)
    y = reshape(y, size(p));
end
end
