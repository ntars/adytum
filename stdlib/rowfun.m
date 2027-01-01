function out = rowfun(fn, T, varargin)
% ROWFUN  Apply fn to each row of a table.
%   rowfun(fn, T)
%   rowfun(fn, T, 'OutputVariableNames', {'S'})
out_names = {};
i = 1;
while i + 1 <= numel(varargin)
    key = lower(char(varargin{i}));
    if strcmp(key, 'outputvariablenames')
        v = varargin{i + 1};
        if ischar(v) || isstring(v)
            out_names = {char(v)};
        else
            out_names = v;
        end
        i = i + 2;
    else
        i = i + 2;
    end
end
is_tbl = istable(T);
if is_tbl
    names = fieldnames(T);
else
    names = {};
end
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
if is_tbl
    if isempty(out_names)
        nm = 'Fun';
        for k = 1:numel(names)
            nm = [nm '_' names{k}];
        end
        out_names = {nm};
    end
    out = table(out, 'VariableNames', out_names);
end
end
