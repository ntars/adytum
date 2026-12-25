function y = prctile(x, p)
% PRCTILE  Percentiles of a data vector.
%   y = prctile(x, p)   percentile(s) at p in [0, 100].
    y = quantile(x, p / 100);
    y = reshape(y, size(p));
end
