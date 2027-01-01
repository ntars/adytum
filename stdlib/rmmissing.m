function y = rmmissing(x, varargin)
% RMMISSING  Remove missing entries (vectors or table rows).
if istable(x)
    names = fieldnames(x);
    n = height(x);
    keep = true(n, 1);
    for j = 1:numel(names)
        col = x.(names{j});
        if isnumeric(col) || islogical(col)
            col = col(:);
            for i = 1:n
                if isnan(col(i))
                    keep(i) = false;
                end
            end
        end
    end
    idx = find(keep);
    if isempty(idx)
        y = x([], :);
    else
        y = x(idx, :);
    end
    return;
end
x = x(:);
y = x(~isnan(x));
end
