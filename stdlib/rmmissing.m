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
if isvector(x)
    if isrow(x)
        y = x(~isnan(x));
        y = reshape(y, 1, numel(y));
    else
        y = x(~isnan(x));
        y = reshape(y, numel(y), 1);
    end
    return;
end
keep = true(size(x, 1), 1);
for r = 1:size(x, 1)
    row = x(r, :);
    if any(isnan(row(:)))
        keep(r) = false;
    end
end
y = x(keep, :);
end
