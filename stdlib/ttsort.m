function T = ttsort(T)
% TTSORT  Sort a timetable by its time column.
t = T.Time;
n = numel(t);
if isstruct(t) && isfield(t, 'Year')
    key = datenum(t);
else
    key = double(t);
end
[~, ix] = sort(key(:));
if isstruct(t)
    ts = t(ix);
else
    ts = t(ix);
end
if size(ts, 1) == size(t, 1) && size(ts, 2) == size(t, 2)
    T.Time = ts;
elseif size(t, 1) == 1 && size(ts, 2) == 1
    T.Time = ts';
elseif size(t, 2) == 1 && size(ts, 1) == 1
    T.Time = ts';
else
    T.Time = ts;
end
names = fieldnames(T);
for k = 1:numel(names)
    nm = names{k};
    if strcmp(nm, 'Time')
        continue;
    end
    col = T.(nm);
    if isvector(col) && numel(col) == n
        c2 = col(ix);
        if size(col, 1) == 1 && size(c2, 2) == 1
            c2 = c2';
        end
        T.(nm) = c2;
    elseif isnumeric(col) && size(col, 1) == n
        T.(nm) = col(ix, :);
    end
end
end
