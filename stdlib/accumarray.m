function out = accumarray(subs, vals, sz, func, fillval)
% ACCUMARRAY  Accumulate values into bins given subscript arrays.
%   accumarray(subs, vals)             default sum, 1-D or multi-D subscripts
%   accumarray(subs, vals, sz)         explicit output size
%   accumarray(subs, vals, sz, func)   aggregate with func (handle or name)
%   accumarray(subs, vals, sz, func, fillval)
if nargin < 2
    error('Adytum:InvalidCall', 'accumarray: expected (subs, vals)');
end
if nargin < 3 || isempty(sz)
    sz = [];
end
if nargin < 4 || isempty(func)
    func = @sum;
end
if nargin < 5 || isempty(fillval)
    fillval = 0;
end
vals = vals(:);
if isvector(subs)
    subs = subs(:);
    D = 1;
    n = numel(subs);
else
    [n, D] = size(subs);
end
if isempty(sz)
    if D == 1
        sz = [max(subs(:)) 1];
    else
        sz = ones(1, D);
        for d = 1:D
            sz(d) = max(subs(:, d));
        end
    end
elseif numel(sz) == 1
    if D == 1
        sz = [sz 1];
    else
        sz = [sz ones(1, D - 1)];
    end
end
if D == 1
    lin = subs;
else
    lin = zeros(n, 1);
    stride = 1;
    for d = 1:D
        col = subs(:, d);
        lin = lin + (col - 1) * stride;
        stride = stride * sz(d);
    end
    lin = lin + 1;
end
nbins = prod(sz);
buckets = cell(nbins, 1);
for k = 1:n
    idx = lin(k);
    if idx < 1 || idx > nbins
        error('Adytum:InvalidArgument', 'accumarray: subscript out of range');
    end
    buckets{idx}(end + 1) = vals(k);
end
out = fillval * ones(sz);
for b = 1:nbins
    if ~isempty(buckets{b})
        out(b) = func(buckets{b});
    end
end
end
