function T = struct2table(S)
% STRUCT2TABLE  Convert a struct array into a table (one typed column per field).
names = fieldnames(S);
n = numel(S);
cols = cell(1, numel(names));
for k = 1:numel(names)
    col = cell(n, 1);
    for r = 1:n
        col{r} = S(r).(names{k});
    end
    first = col{1};
    if isnumeric(first) && isscalar(first)
        v = zeros(n, 1);
        for r = 1:n
            v(r) = col{r};
        end
        cols{k} = v;
    elseif islogical(first) && isscalar(first)
        v = false(n, 1);
        for r = 1:n
            v(r) = col{r};
        end
        cols{k} = v;
    elseif isstring(first) && isscalar(first)
        vals = [col{:}];
        cols{k} = reshape(vals, n, 1);
    elseif ischar(first) && n == 1
        cols{k} = first;
    else
        cols{k} = col;
    end
end
T = table(cols{:}, 'VariableNames', names);
end
