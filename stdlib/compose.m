function out = compose(fmt, varargin)
% COMPOSE  Format data with a sprintf format, vectorized over arrays.
%   compose(fmt, A) returns a char scalar for scalar input, or a cell array
%   of character vectors (or a string array when fmt is a string) matching
%   the size of A. Multiple inputs are expanded elementwise with scalar
%   expansion.
use_string = false;
if isstring(fmt)
    use_string = true;
    fmt = char(fmt);
end
if ~ischar(fmt)
    error('Adytum:InvalidArgument', 'compose: format must be a char or string');
end
nargs = numel(varargin);
if nargs == 0
    s = sprintf(fmt);
    if use_string
        out = string(s);
    else
        out = s;
    end
    return;
end
shape = [1 1];
any_array = false;
for k = 1:nargs
    a = varargin{k};
    if iscell(a) || isstring(a) || numel(a) > 1
        if numel(a) > 1 || ~(iscell(a) || isstring(a))
            any_array = true;
        end
        if numel(a) > prod(shape)
            shape = size(a);
        end
    elseif iscell(a) || isstring(a)
        any_array = true;
    end
end
% A 1x1 cell/string also gives a 1x1 cell/string result? MATLAB: scalar
% string format with scalar input returns scalar.
if ~any_array
    args = cell(1, nargs);
    for k = 1:nargs
        args{k} = compose_scalar(varargin{k});
    end
    s = sprintf(fmt, args{:});
    if use_string
        out = string(s);
    else
        out = s;
    end
    return;
end
n = prod(shape);
if n == 0
    if use_string
        out = strings(shape);
    else
        out = cell(1, 0);
        out = reshape(out, shape);
    end
    return;
end
res = cell(1, n);
args = cell(1, nargs);
for i = 1:n
    for k = 1:nargs
        a = varargin{k};
        na = numel(a);
        if na == 1
            args{k} = compose_scalar(a);
        elseif na == n
            if iscell(a)
                args{k} = compose_scalar(a{i});
            elseif isstring(a)
                args{k} = char(a(i));
            else
                args{k} = a(i);
            end
        else
            error('Adytum:DimensionsMismatch', 'compose: input sizes are incompatible');
        end
    end
    res{i} = sprintf(fmt, args{:});
end
out = reshape(res, shape);
if use_string
    out = string(out);
end
end

function v = compose_scalar(a)
if iscell(a)
    v = a{1};
elseif isstring(a)
    v = char(a);
elseif ischar(a)
    v = a;
else
    v = a;
end
end
