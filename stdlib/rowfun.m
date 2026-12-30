function out = rowfun(fn, T)
% ROWFUN  Apply fn to each row of a table, returning a column vector.
%   out = rowfun(@(a, b) a + b, table([1;2], [10;20], 'VariableNames', {'A', 'B'}))
%   Each row's column values are passed as separate arguments to fn.
names = fieldnames(T);
n = height(T);
out = zeros(n, 1);
for r = 1:n
    vals = cell(1, numel(names));
    for k = 1:numel(names)
        col = T.(names{k});
        if iscell(col)
            vals{k} = col{r};
        else
            vals{k} = col(r);
        end
    end
    v = fn(vals{:});
    out(r) = v;
end
end
