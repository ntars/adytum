function y = fillmissing(x, method, varargin)
% FILLMISSING  Fill missing entries (linear interpolation; tables supported).
if nargin < 2 || isempty(method), method = 'linear'; end
if istable(x)
    names = fieldnames(x);
    cols = cell(1, numel(names));
    for j = 1:numel(names)
        col = x.(names{j});
        if isnumeric(col) || islogical(col)
            cols{j} = fillmissing(col, method);
        else
            cols{j} = col;
        end
    end
    y = table(cols{:}, 'VariableNames', names);
    return;
end
if isvector(x)
    y = reshape(fill_vector(x(:), method), size(x));
else
    y = x;
    for c = 1:size(x, 2)
        y(:, c) = fill_vector(x(:, c), method);
    end
end
end

function y = fill_vector(x, method)
n = numel(x);
y = x;
for k = 1:n
    if isnan(x(k))
        prev = 0;
        for i = k - 1:-1:1
            if ~isnan(x(i))
                prev = i;
                break;
            end
        end
        next = 0;
        for i = k + 1:n
            if ~isnan(x(i))
                next = i;
                break;
            end
        end
        if prev == 0 && next == 0
            y(k) = NaN;
        elseif prev == 0
            y(k) = x(next);
        elseif next == 0
            y(k) = x(prev);
        else
            t = (k - prev) / (next - prev);
            y(k) = x(prev) + t * (x(next) - x(prev));
        end
    end
end
end
