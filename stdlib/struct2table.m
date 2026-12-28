function T = struct2table(S)
% STRUCT2TABLE  Convert a struct array into a table (one column per field).
names = fieldnames(S);
n = numel(S);
args = {};
for k = 1:numel(names)
    col = cell(n, 1);
    for r = 1:n
        col{r} = S(r).(names{k});
    end
    args{end + 1} = names{k};
    args{end + 1} = col;
end
T = table(args{:});
end
