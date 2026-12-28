function T = cell2table(C)
% CELL2TABLE  Convert a cell array into a table (columns Var1..Varn).
[n, m] = size(C);
args = {};
for k = 1:m
    col = cell(n, 1);
    for r = 1:n
        col{r} = C{r, k};
    end
    args{end + 1} = sprintf('Var%d', k);
    args{end + 1} = col;
end
T = table(args{:});
end
