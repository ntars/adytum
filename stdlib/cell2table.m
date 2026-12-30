function T = cell2table(C)
% CELL2TABLE  Convert a cell array into a table (columns Var1..Varn).
[n, m] = size(C);
cols = cell(1, m);
names = cell(1, m);
for k = 1:m
    col = cell(n, 1);
    for r = 1:n
        col{r} = C{r, k};
    end
    cols{k} = col;
    names{k} = sprintf('Var%d', k);
end
T = table(cols{:}, 'VariableNames', names);
end
