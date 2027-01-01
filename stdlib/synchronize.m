function J = synchronize(A, B)
% SYNCHRONIZE  Join two timetables onto the union of their times (sorted).
ta = A.Time(:);
tb = B.Time(:);
common = sort(unique([ta; tb]));
n = numel(common);
names_a = timetable_var_names(A, 'DataA');
names_b = timetable_var_names(B, 'DataB');
all_cols = {};
all_names = {};
for k = 1:numel(names_a)
    all_cols{end + 1} = fill_col(timetable_col(A, names_a{k}), ta, common, n);
    all_names{end + 1} = names_a{k};
end
for k = 1:numel(names_b)
    nm = names_b{k};
    suffix = 2;
    while any(strcmp(all_names, nm))
        nm = sprintf('%s_%d', names_b{k}, suffix);
        suffix = suffix + 1;
    end
    all_cols{end + 1} = fill_col(timetable_col(B, names_b{k}), tb, common, n);
    all_names{end + 1} = nm;
end
Data = [];
for k = 1:numel(all_cols)
    col = all_cols{k};
    if isnumeric(col) && isvector(col)
        col = col(:);
    end
    if k == 1
        Data = col;
    elseif isnumeric(Data) && isnumeric(col)
        Data = [Data col];
    end
end
if isempty(Data)
    Data = NaN(n, numel(all_cols));
end
J = struct('Time', common, 'Data', Data);
for k = 1:numel(all_names)
    J.(all_names{k}) = all_cols{k};
end
end

function names = timetable_var_names(T, default_name)
f = fieldnames(T);
names = {};
for k = 1:numel(f)
    if ~strcmp(f{k}, 'Time') && ~strcmp(f{k}, 'Data') && ~strcmp(f{k}, 'Properties')
        names{end + 1} = f{k};
    end
end
if isempty(names) || (numel(names) == 1 && strcmp(names{1}, 'Var1'))
    names = {default_name};
end
end

function col = timetable_col(T, name)
if isfield(T, name)
    col = T.(name);
else
    col = T.Data;
end
end

function col = fill_col(src, st, common, n)
if isnumeric(src) || islogical(src)
    src = src(:);
    col = NaN(n, 1);
    for i = 1:n
        idx = find(st == common(i), 1);
        if ~isempty(idx)
            col(i) = src(idx);
        end
    end
elseif iscell(src)
    src = src(:);
    col = cell(n, 1);
    for i = 1:n
        idx = find(st == common(i), 1);
        if ~isempty(idx)
            col{i} = src{idx};
        else
            col{i} = '';
        end
    end
else
    src = src(:);
    col = repmat(src(1), n, 1);
    for i = 1:n
        idx = find(st == common(i), 1);
        if ~isempty(idx)
            col(i) = src(idx);
        end
    end
end
end
