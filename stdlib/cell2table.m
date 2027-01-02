function T = cell2table(C, varargin)
% CELL2TABLE  Convert a cell array into a table (one column per cell column).
%   Numeric-scalar columns become double columns; others stay cellstr/cells.
%   T = cell2table(C, 'VariableNames', {...})
names = {};
rownames = {};
k = 1;
while k + 1 <= numel(varargin)
    if ischar(varargin{k}) && strcmpi(varargin{k}, 'VariableNames')
        names = varargin{k + 1};
    elseif ischar(varargin{k}) && strcmpi(varargin{k}, 'RowNames')
        rownames = varargin{k + 1};
    end
    k = k + 2;
end
[n, m] = size(C);
cols = cell(1, m);
colnames = cell(1, m);
for c = 1:m
    isnum = true;
    for r = 1:n
        v = C{r, c};
        if ~(isnumeric(v) && isscalar(v))
            isnum = false;
        end
    end
    if isnum
        v = zeros(n, 1);
        for r = 1:n
            v(r) = C{r, c};
        end
        cols{c} = v;
    else
        col = cell(n, 1);
        for r = 1:n
            col{r} = C{r, c};
        end
        cols{c} = col;
    end
    if numel(names) >= c
        colnames{c} = names{c};
    else
        colnames{c} = sprintf('Var%d', c);
    end
end
if isempty(rownames)
    T = table(cols{:}, 'VariableNames', colnames);
else
    T = table(cols{:}, 'VariableNames', colnames, 'RowNames', rownames);
end
end
