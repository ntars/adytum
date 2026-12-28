function h = fspecial(type, varargin)
% FSPECIAL  Create a predefined 2-D filter ('average' or 'gaussian').
t = lower(type);
if strcmp(t, 'average')
    n = 3;
    if numel(varargin) >= 1
        n = varargin{1};
    end
    h = ones(n, n) / (n * n);
elseif strcmp(t, 'gaussian')
    n = 3;
    sigma = 0.5;
    if numel(varargin) >= 1
        n = varargin{1};
    end
    if numel(varargin) >= 2
        sigma = varargin{2};
    end
    h = zeros(n, n);
    c = (n + 1) / 2;
    for i = 1:n
        for j = 1:n
            h(i, j) = exp(-((i - c)^2 + (j - c)^2) / (2 * sigma * sigma));
        end
    end
    h = h / sum(h(:));
else
    error('Adytum:InvalidArgument', 'fspecial: unknown filter type');
end
end
