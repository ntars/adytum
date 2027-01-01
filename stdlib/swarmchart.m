function h = swarmchart(varargin)
% SWARMCHART  Swarm scatter chart with deterministic jitter (headless).
%   H = SWARMCHART(X, Y) draws a scatter plot where points sharing both the
%   same X and the same Y are displaced horizontally by symmetric offsets
%   step*((1:m)-(m+1)/2) with default step 0.1 (option 'Width', W changes the
%   step).  Optional SZ and C arguments follow BUBBLECHART semantics.
%   H is a struct with Type 'swarmchart', XData (jittered), YData,
%   OriginalX, Offsets, SizeData, CData, Width and Figure.
if numel(varargin) < 2
    error('Adytum:InvalidArgument', 'swarmchart: requires x and y');
end
x = varargin{1};
y = varargin{2};
pos = 3;
sz = [];
c = [];
width = 0.1;
if pos <= numel(varargin) && (isnumeric(varargin{pos}) || islogical(varargin{pos}))
    sz = varargin{pos};
    pos = pos + 1;
end
if pos <= numel(varargin)
    v = varargin{pos};
    if isnumeric(v) || islogical(v)
        c = v;
        pos = pos + 1;
    elseif (ischar(v) || isstring(v)) && ~strcmpi(char(v), 'Width')
        c = v;
        pos = pos + 1;
    end
end
while pos <= numel(varargin)
    key = varargin{pos};
    if ~(ischar(key) || isstring(key))
        error('Adytum:InvalidArgument', 'swarmchart: options must be name-value pairs');
    end
    if pos + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'swarmchart: option value missing');
    end
    key = lower(char(key));
    val = varargin{pos + 1};
    if strcmp(key, 'width')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || ~isfinite(val) || val <= 0
            error('Adytum:InvalidArgument', 'swarmchart: Width must be a positive scalar');
        end
        width = double(val);
    else
        error('Adytum:InvalidArgument', 'swarmchart: unknown option ''%s''', char(key));
    end
    pos = pos + 2;
end
if ~(isnumeric(x) || islogical(x)) || ~isvector(x) || isempty(x)
    error('Adytum:InvalidArgument', 'swarmchart: x must be a nonempty numeric vector');
end
if ~(isnumeric(y) || islogical(y)) || ~isvector(y) || numel(y) ~= numel(x)
    error('Adytum:InvalidArgument', 'swarmchart: y must match x in length');
end
xv = double(x(:).');
yv = double(y(:).');
n = numel(xv);
if any(~isfinite(xv)) || any(~isfinite(yv))
    error('Adytum:InvalidArgument', 'swarmchart: x and y must be finite');
end
if isempty(sz)
    szv = 6 * ones(1, n);
else
    if ~(isnumeric(sz) || islogical(sz)) || isempty(sz)
        error('Adytum:InvalidArgument', 'swarmchart: sz must be numeric');
    end
    if numel(sz) == 1
        szv = double(sz) * ones(1, n);
    elseif isvector(sz) && numel(sz) == n
        szv = double(sz(:).');
    else
        error('Adytum:InvalidArgument', 'swarmchart: sz must be a scalar or match x in length');
    end
    if any(~isfinite(szv)) || any(szv < 0)
        error('Adytum:InvalidArgument', 'swarmchart: sz must be finite and nonnegative');
    end
end
cdata = [];
if ~isempty(c)
    if ischar(c) || isstring(c)
        cdata = char(c);
    elseif isnumeric(c) || islogical(c)
        if size(c, 1) == n && size(c, 2) == 3
            cdata = double(c);
        elseif numel(c) == n
            cdata = double(c(:).');
        elseif numel(c) == 3
            cdata = double(c(:).');
        else
            error('Adytum:InvalidArgument', 'swarmchart: color data must match x in length');
        end
    else
        error('Adytum:InvalidArgument', 'swarmchart: invalid color data');
    end
end
offsets = zeros(1, n);
ux = unique(xv);
for g = 1:numel(ux)
    idxs = [];
    for i = 1:n
        if xv(i) == ux(g)
            idxs(end + 1) = i;
        end
    end
    uy = unique(yv(idxs));
    for q = 1:numel(uy)
        jj = [];
        for i = 1:numel(idxs)
            if yv(idxs(i)) == uy(q)
                jj(end + 1) = idxs(i);
            end
        end
        m = numel(jj);
        for r = 1:m
            offsets(jj(r)) = width * (r - (m + 1) / 2);
        end
    end
end
xadj = xv + offsets;
scatter(xadj, yv);
fig = gcf;
h = struct('Type', 'swarmchart', 'XData', xadj, 'YData', yv, ...
    'OriginalX', xv, 'Offsets', offsets, 'SizeData', szv, 'CData', cdata, ...
    'Width', width, 'Figure', fig);
end
