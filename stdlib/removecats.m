function c = removecats(c, remcats)
% REMOVECATS  Remove categories; values in removed categories become <undefined>.
if ~iscategorical(c)
    error('Adytum:InvalidArgument', 'removecats: expected a categorical array');
end
if ischar(remcats)
    remcats = {remcats};
end
cats = c.Categories;
vals = c.Values;
keep = {};
for j = 1:numel(cats)
    drop = 0;
    for k = 1:numel(remcats)
        if strcmp(cats{j}, remcats{k})
            drop = 1;
            break;
        end
    end
    if ~drop
        keep{end + 1} = cats{j};
    end
end
for j = 1:numel(vals)
    for k = 1:numel(remcats)
        if strcmp(vals{j}, remcats{k})
            vals{j} = '<undefined>';
            break;
        end
    end
end
c.Categories = keep;
c.Values = vals;
end
