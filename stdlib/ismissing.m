function tf = ismissing(x)
% ISMISSING  True where elements are missing (NaN, categorical undefined,
% missing string elements, or empty/NaN table entries).
if istable(x)
    names = fieldnames(x);
    cols = cell(1, numel(names));
    for j = 1:numel(names)
        cols{j} = ismissing(x.(names{j}));
    end
    tf = table(cols{:}, 'VariableNames', names);
    return;
end
if isstruct(x) && isfield(x, 'NaT')
    nat = x.NaT;
    if iscell(nat)
        tf = false(size(nat));
        for k = 1:numel(nat)
            tf(k) = logical(nat{k});
        end
    else
        tf = logical(nat);
    end
    if numel(tf) == numel(x)
        tf = reshape(tf, size(x));
    end
    return;
end
if ischar(x)
    tf = false(size(x));
    if isempty(x)
        tf = true;
    end
    return;
end
if isstring(x)
    tf = false(size(x));
    for k = 1:numel(x)
        s = char(x(k));
        if numel(s) == 1 && double(s) == 0
            tf(k) = true;
        end
    end
    return;
end
if iscell(x)
    tf = false(size(x));
    for k = 1:numel(x)
        v = x{k};
        if ischar(v) && (isempty(v) || strcmp(v, '<missing>'))
            tf(k) = true;
        elseif isnumeric(v) && isnan(v)
            tf(k) = true;
        end
    end
    return;
end
if isstruct(x) && isfield(x, 'Values') && isfield(x, 'Categories')
    vals = x.Values;
    tf = false(size(vals));
    for k = 1:numel(vals)
        v = vals{k};
        if ischar(v) && (isempty(v) || strcmp(v, '<undefined>'))
            tf(k) = true;
        end
    end
    return;
end
tf = isnan(x);
end
