function y = repelem(A, varargin)
% REPELEM  Repeat elements of an array.
%   W = repelem(V, N) repeats each element of vector V N times (scalar N),
%   or element V(i) N(i) times (N has same number of elements as V).
%   For an array A, a vector N of length NDIMS(A) gives the repeat count
%   along each dimension.
%   W = repelem(A, R1, R2, ...) repeats A along dimensions 1, 2, ... by
%   scalar non-negative integer counts R1, R2, ...
if nargin < 2
    error('Adytum:InvalidArgument', 'repelem: expected repeat counts');
end
nd = max(2, ndims(A));
sz = zeros(1, nd);
for d = 1:nd
    sz(d) = size(A, d);
end
rpt = cell(1, nd);
for d = 1:nd
    rpt{d} = 1;
end
if nargin == 2
    n = double(varargin{1});
    if isempty(n)
        rpt{1} = 0;
        rpt{2} = 0;
    elseif isscalar(n)
        if nd == 2 && sz(1) == 1 && sz(2) > 1
            rpt{2} = n;
        elseif nd == 2 && sz(2) == 1 && sz(1) > 1
            rpt{1} = n;
        else
            for d = 1:nd
                rpt{d} = n;
            end
        end
    elseif numel(n) == numel(A) && (sz(1) == 1 || sz(2) == 1)
        if sz(1) == 1
            rpt{2} = n(:)';
        else
            rpt{1} = n(:)';
        end
    elseif numel(n) == nd
        for d = 1:nd
            rpt{d} = n(d);
        end
    else
        error('Adytum:InvalidArgument', 'repelem: repeat counts must match array dimensions');
    end
else
    if nargin - 1 > nd
        error('Adytum:InvalidArgument', 'repelem: too many repeat counts');
    end
    for k = 1:(nargin - 1)
        rpt{k} = double(varargin{k});
    end
end
ix = cell(1, nd);
for d = 1:nd
    rd = rpt{d};
    ids = [];
    for i = 1:sz(d)
        cnt = rd;
        if ~isscalar(cnt)
            if numel(cnt) ~= sz(d)
                error('Adytum:InvalidArgument', 'repelem: repeat count vector length must match dimension');
            end
            cnt = cnt(i);
        end
        if isnan(cnt) || cnt < 0 || cnt ~= floor(cnt)
            error('Adytum:InvalidArgument', 'repelem: repeat counts must be non-negative integers');
        end
        if cnt > 0
            ids = [ids i * ones(1, cnt)];
        end
    end
    ix{d} = ids;
end
y = A(ix{:});
end
