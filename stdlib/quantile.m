function y = quantile(x, p)
% QUANTILE  Quantiles of a data vector (linear interpolation).
%   y = quantile(x)      median (p = 0.5).
%   y = quantile(x, p)   quantile(s) at probability p (0 <= p <= 1).
%   p may be a scalar or a vector; y has the same shape as p.
    if nargin < 2
        p = 0.5;
    end
    x = sort(x(:));
    n = numel(x);
    if n == 0
        y = NaN * ones(size(p));
        return;
    elseif n == 1
        y = x(1) * ones(size(p));
        return;
    end
    % MATLAB-style position: 1 + (n-1)*p
    pp = p(:);
    pos = 1 + (n - 1) * pp;
    lo = floor(pos);
    hi = ceil(pos);
    frac = pos - lo;
    lo = max(1, min(n, lo));
    hi = max(1, min(n, hi));
    y = (1 - frac) .* x(lo) + frac .* x(hi);
    y = reshape(y, size(p));
end
