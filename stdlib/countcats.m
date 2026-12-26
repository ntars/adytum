function c = countcats(x)
% COUNTCATS  Counts of observations per category.
cats = x.Categories;
counts = zeros(1, numel(cats));
for k = 1:numel(x.Values)
    v = x.Values{k};
    for j = 1:numel(cats)
        if strcmp(v, cats{j})
            counts(j) = counts(j) + 1;
            break;
        end
    end
end
c = counts;
end
