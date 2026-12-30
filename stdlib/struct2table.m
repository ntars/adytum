function T = struct2table(S)
% STRUCT2TABLE  Convert a struct array into a table (one column per field).
names = fieldnames(S);
n = numel(S);
cols = cell(1, numel(names));
for k = 1:numel(names)
    col = cell(n, 1);
    for r = 1:n
        col{r} = S(r).(names{k});
    end
    cols{k} = col;
end
T = table(cols{:}, 'VariableNames', names);
end
