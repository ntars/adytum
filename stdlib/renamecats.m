function c = renamecats(c, oldnames, newnames)
% RENAMECATS  Rename categories (and matching values) in a categorical array.
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'renamecats: expected a categorical array');
end
if ischar(oldnames)
    oldnames = {oldnames};
end
if ischar(newnames)
    newnames = {newnames};
end
cats = c.Categories;
vals = c.Values;
for k = 1:numel(oldnames)
    for j = 1:numel(cats)
        if strcmp(cats{j}, oldnames{k})
            cats{j} = newnames{k};
        end
    end
    for j = 1:numel(vals)
        if strcmp(vals{j}, oldnames{k})
            vals{j} = newnames{k};
        end
    end
end
c.Categories = cats;
c.Values = vals;
end
