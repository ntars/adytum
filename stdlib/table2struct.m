function s = table2struct(T)
% TABLE2STRUCT  Convert a table into a struct array (one element per row).
names = fieldnames(T);
n = height(T);
if n == 0
    s = struct();
    for k = 1:numel(names)
        s(1).(names{k}) = [];
    end
    s = s([]);
    return;
end
for r = 1:n
    for k = 1:numel(names)
        col = T.(names{k});
        if iscell(col)
            s(r).(names{k}) = col{r};
        else
            s(r).(names{k}) = col(r);
        end
    end
end
s = s(:);
end
