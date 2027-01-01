function y = normalize(x, varargin)
% NORMALIZE  Center and scale data (default zscore).
method = 'zscore';
if nargin >= 2 && ~isempty(varargin{1}) && (ischar(varargin{1}) || isstring(varargin{1}))
    method = lower(char(varargin{1}));
end
if strcmp(method, 'center')
    y = x - mean(x(:));
    return;
end
if strcmp(method, 'range')
    lo = min(x(:));
    hi = max(x(:));
    if hi == lo
        y = zeros(size(x));
    else
        y = (x - lo) ./ (hi - lo);
    end
    return;
end
if strcmp(method, 'medianiqr')
    m = median(x(:));
    q = prctile(x(:), 75) - prctile(x(:), 25);
    if q == 0
        y = zeros(size(x)) + NaN;
    else
        y = (x - m) ./ q;
    end
    return;
end
if ~strcmp(method, 'zscore') && ~strcmp(method, '')
    error('Adytum:InvalidArgument', 'normalize: unknown method ''%s''', method);
end
mu = mean(x(:));
sd = std(x(:));
if sd == 0
    y = zeros(size(x)) + NaN;
else
    y = (x - mu) ./ sd;
end
end
