function [N, edges, bin] = histcounts(x, varargin)
% HISTCOUNTS  Histogram counts with explicit edges or equal-width bins.
orig_size = size(x);
x_row = size(x, 1) == 1 && size(x, 2) > 1;
x = x(:);
edges = [];
nbins = [];
normalize = 'count';
i = 1;
if nargin >= 2 && isnumeric(varargin{1})
    v = varargin{1};
    if numel(v) > 1
        edges = v(:);
        i = 2;
    else
        nbins = v;
        i = 2;
    end
end
while i <= numel(varargin)
    if (ischar(varargin{i}) || isstring(varargin{i})) && i < numel(varargin)
        key = lower(char(varargin{i}));
        if strcmp(key, 'normalization')
            normalize = lower(char(varargin{i + 1}));
            i = i + 2;
            continue;
        elseif strcmp(key, 'binedges')
            edges = varargin{i + 1}(:);
            i = i + 2;
            continue;
        elseif strcmp(key, 'numbins')
            nbins = varargin{i + 1};
            i = i + 2;
            continue;
        end
    end
    i = i + 1;
end
if isempty(edges)
    if isempty(nbins)
        nbins = 10;
    end
    mn = min(x);
    mx = max(x);
    if mn == mx
        edges = linspace(mn - 0.5, mx + 0.5, nbins + 1)';
    else
        edges = linspace(mn, mx, nbins + 1)';
    end
end
nb = numel(edges) - 1;
N = zeros(1, nb);
bin = zeros(numel(x), 1);
for k = 1:numel(x)
    v = x(k);
    if isnan(v) || v < edges(1) || v > edges(end)
        bin(k) = 0;
        continue;
    end
    if v == edges(end)
        idx = nb;
    else
        idx = find(v >= edges(1:nb) & v < edges(2:end), 1);
        if isempty(idx)
            idx = nb;
        end
    end
    bin(k) = idx;
    N(idx) = N(idx) + 1;
end
bin = reshape(bin, orig_size);
total = sum(N);
switch normalize
    case 'count'
    case 'probability'
        if total > 0
            N = N / total;
        end
    case 'pdf'
        widths = diff(edges)';
        if total > 0
            N = N ./ (total .* widths);
        end
    case 'cdf'
        if total > 0
            N = cumsum(N) / total;
        end
    case 'cumcount'
        N = cumsum(N);
end
if x_row
    edges = edges';
end
end
