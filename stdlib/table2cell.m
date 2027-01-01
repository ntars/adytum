function C = table2cell(T)
% TABLE2CELL  Convert a table into a cell array (one column per variable).
names = fieldnames(T);
n = height(T);
m = numel(names);
C = cell(n, m);
for k = 1:m
    col = T.(names{k});
    for r = 1:n
        if iscell(col)
            C{r, k} = col{r};
        else
            C{r, k} = col(r);
        end
    end
end
end
