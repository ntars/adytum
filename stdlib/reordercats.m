function c = reordercats(c, order)
% REORDERCATS  Reorder categories to the given order (names must exist).
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'reordercats: expected a categorical array');
end
if ischar(order)
    order = {order};
end
cats = c.Categories;
newcats = {};
for k = 1:numel(order)
    for j = 1:numel(cats)
        if strcmp(cats{j}, order{k})
            newcats{end + 1} = cats{j};
            break;
        end
    end
end
c.Categories = newcats;
end
