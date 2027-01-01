function y = smoothdata(x, method, window)
% SMOOTHDATA  Smooth noisy data (moving window methods).
if nargin < 2 || isempty(method)
    method = 'movmean';
    if nargin < 3, window = 3; end
elseif isnumeric(method)
    window = method;
    method = 'movmean';
else
    if nargin < 3 || isempty(window), window = 3; end
end
if isnumeric(window)
    w = window;
else
    w = 3;
end
m = lower(char(method));
if strcmp(m, 'movmedian')
    y = movmedian(x, w);
elseif strcmp(m, 'movsum')
    y = movsum(x, w);
elseif strcmp(m, 'movmax')
    y = movmax(x, w);
elseif strcmp(m, 'movmin')
    y = movmin(x, w);
elseif strcmp(m, 'movmean') || strcmp(m, 'gaussian') || strcmp(m, 'lowess') || strcmp(m, 'loess') || strcmp(m, 'sgolay')
    y = movmean(x, w);
else
    error('Adytum:InvalidArgument', 'smoothdata: unsupported method ''%s''', method);
end
end
