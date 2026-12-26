function [N, edges] = histcounts(x, varargin)
% HISTCOUNTS  Histogram counts with equal-width bins.
    if nargin < 2
        nbins = 10;
    else
        nbins = varargin{1};
    end
    x = x(:);
    mn = min(x);
    mx = max(x);
    edges = linspace(mn, mx, nbins + 1);
    N = zeros(1, nbins);
    for k = 1:numel(x)
        v = x(k);
        if v == mx
            N(nbins) = N(nbins) + 1;
        else
            idx = floor((v - mn) / (mx - mn) * nbins) + 1;
            if idx < 1, idx = 1; end
            if idx > nbins, idx = nbins; end
            N(idx) = N(idx) + 1;
        end
    end
end
