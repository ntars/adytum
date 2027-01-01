function c = addcats(c, newcats, varargin)
% ADDCATS  Append or insert new categories into a categorical array.
%   addcats(c, newcats)
%   addcats(c, newcats, 'Before', name_or_index)
%   addcats(c, newcats, 'After', name_or_index)
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'addcats: expected a categorical array');
end
if ischar(newcats) || isstring(newcats)
    newcats = {char(newcats)};
end
where = '';
ref = [];
i = 1;
while i + 1 <= numel(varargin)
    key = lower(char(varargin{i}));
    if strcmp(key, 'before')
        where = 'before';
        ref = varargin{i + 1};
        i = i + 2;
    elseif strcmp(key, 'after')
        where = 'after';
        ref = varargin{i + 1};
        i = i + 2;
    else
        i = i + 1;
    end
end
cats = c.Categories;
pos = numel(cats) + 1;
if ~isempty(where)
    if ischar(ref) || isstring(ref)
        target = char(ref);
        for j = 1:numel(cats)
            if strcmp(cats{j}, target)
                pos = j;
                break;
            end
        end
        if strcmp(where, 'after')
            pos = pos + 1;
        end
    elseif isnumeric(ref) && isscalar(ref)
        pos = round(double(ref));
        if strcmp(where, 'after')
            pos = pos + 1;
        end
        pos = max(1, min(numel(cats) + 1, pos));
    end
end
for k = 1:numel(newcats)
    v = newcats{k};
    if isstring(v), v = char(v); end
    found = 0;
    for j = 1:numel(cats)
        if strcmp(v, cats{j})
            found = 1;
            break;
        end
    end
    if ~found
        if pos <= numel(cats)
            cats = [cats(1:pos-1), {v}, cats(pos:end)];
        else
            cats{end + 1} = v;
        end
        if strcmp(where, 'after') || isempty(where)
            pos = pos + 1;
        else
            pos = pos + 1;
        end
    end
end
c.Categories = cats;
end
