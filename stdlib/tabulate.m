function M = tabulate(x)
% TABULATE  Frequency table [value, count, percent] for numeric/cellstr vector.
if iscell(x)
    x = cellstr_to_strings(x);
end
if ischar(x)
    % char matrix rows or single string
    if size(x, 1) > 1
        vals = cell(size(x, 1), 1);
        for i = 1:size(x, 1)
            vals{i} = deblank(x(i, :));
        end
        x = vals;
    else
        x = {x};
    end
end
v = x(:);
u = unique(v);
M = zeros(numel(u), 3);
for i = 1:numel(u)
    if iscell(u)
        c = sum(strcmp(v, u{i}));
    else
        c = sum(v == u(i));
    end
    if isnumeric(u)
        M(i, 1) = u(i);
    else
        M(i, 1) = i;
    end
    M(i, 2) = c;
    M(i, 3) = 100 * c / numel(v);
end
end

function c = cellstr_to_strings(x)
c = x;
end
