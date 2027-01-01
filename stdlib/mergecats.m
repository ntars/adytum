function c = mergecats(c, oldnames, newname)
% MERGECATS  Merge several categories into a single category.
%   mergecats(c, oldnames, newname)
%   mergecats(c, oldnames)   uses the first old name as the merged name
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'mergecats: expected a categorical array');
end
if ischar(oldnames) || isstring(oldnames)
    oldnames = {char(oldnames)};
end
if nargin < 3 || isempty(newname)
    newname = oldnames{1};
end
newname = char(newname);
cats = c.Categories;
vals = c.Values;
newcats = {};
for j = 1:numel(cats)
    v = cats{j};
    hit = 0;
    for k = 1:numel(oldnames)
        if strcmp(v, oldnames{k})
            hit = 1;
            break;
        end
    end
    if hit
        v = newname;
    end
    dup = 0;
    for m = 1:numel(newcats)
        if strcmp(newcats{m}, v)
            dup = 1;
            break;
        end
    end
    if ~dup
        newcats{end + 1} = v;
    end
end
for j = 1:numel(vals)
    for k = 1:numel(oldnames)
        if strcmp(vals{j}, oldnames{k})
            vals{j} = newname;
            break;
        end
    end
end
c.Categories = newcats;
c.Values = vals;
end
