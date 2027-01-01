function T = ttsort(T)
% TTSORT  Sort a timetable by its time column.
n = numel(T.Time);
[ts, ix] = sort(T.Time(:));
T.Time = ts';
names = fieldnames(T);
for k = 1:numel(names)
    nm = names{k};
    if strcmp(nm, 'Time')
        continue;
    end
    col = T.(nm);
    if isvector(col) && numel(col) == n
        T.(nm) = col(ix);
    elseif isnumeric(col) && size(col, 1) == n
        T.(nm) = col(ix, :);
    end
end
end
