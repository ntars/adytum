function c = categorical(x, varargin)
% CATEGORICAL  Categorical array (struct): Categories (sorted unique) + Values.
%   categorical(values)
%   categorical(values, valueset)
%   categorical(..., 'Ordinal', true)
if isstring(x)
    vals = cell(size(x));
    for k = 1:numel(x)
        vals{k} = char(x(k));
    end
elseif iscell(x)
    vals = x;
elseif ischar(x)
    vals = {x};
elseif isnumeric(x)
    vals = cell(size(x));
    for k = 1:numel(x)
        vals{k} = num2str(x(k));
    end
else
    error('Adytum:InvalidArgument', 'categorical: expected a cell array, string array or numeric array');
end
valueset = {};
ordinal = false;
i = 1;
while i <= numel(varargin)
    a = varargin{i};
    if (ischar(a) || isstring(a)) && i < numel(varargin)
        key = lower(char(a));
        if strcmp(key, 'ordinal')
            ordinal = logical(varargin{i + 1});
            i = i + 2;
            continue;
        elseif strcmp(key, 'protected') || strcmp(key, 'modifiers')
            i = i + 2;
            continue;
        end
    end
    if ischar(a) || isstring(a)
        valueset = {char(a)};
    elseif iscell(a)
        valueset = a;
    else
        error('Adytum:InvalidArgument', 'categorical: invalid valueset');
    end
    i = i + 1;
end
if (iscell(x) || isstring(x)) && isvector(vals) && numel(vals) > 1
    vals = vals(:);
end
for k = 1:numel(vals)
    if isstring(vals{k})
        vv = char(vals{k});
        if numel(vv) == 1 && double(vv) == 0
            vals{k} = '<undefined>';
        else
            vals{k} = vv;
        end
    elseif isnumeric(vals{k})
        if isempty(vals{k}) || isnan(vals{k})
            vals{k} = '<undefined>';
        else
            vals{k} = num2str(vals{k});
        end
    elseif ischar(vals{k}) && isempty(vals{k})
        vals{k} = '<undefined>';
    end
end
if isempty(valueset)
    cats = {};
    for k = 1:numel(vals)
        v = vals{k};
        if ischar(v) && strcmp(v, '<undefined>')
            continue;
        end
        found = 0;
        for j = 1:numel(cats)
            if strcmp(v, cats{j})
                found = 1;
                break;
            end
        end
        if ~found
            cats{end + 1} = v;
        end
    end
    if numel(cats) > 1 && ~ordinal
        cats = sort(cats);
    end
else
    cats = {};
    for k = 1:numel(valueset)
        v = valueset{k};
        if isstring(v), v = char(v); end
        cats{k} = v;
    end
end
c.Categories = cats;
c.Values = vals;
c.Ordinal = ordinal;
end
