function c = addcats(c, newcats)
% ADDCATS  Append new categories to a categorical array.
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'addcats: expected a categorical array');
end
if ischar(newcats)
    newcats = {newcats};
end
cats = c.Categories;
for k = 1:numel(newcats)
    v = newcats{k};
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
c.Categories = cats;
end
