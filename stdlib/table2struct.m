function s = table2struct(T)
% TABLE2STRUCT  Convert a table into a struct array (one element per row).
names = fieldnames(T);
n = height(T);
for r = 1:n
    for k = 1:numel(names)
        col = T.(names{k});
        s(r).(names{k}) = col(r);
    end
end
end
