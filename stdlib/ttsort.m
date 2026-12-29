function T = ttsort(T)
% TTSORT  Sort a timetable by its time column.
[ts, ix] = sort(T.Time(:));
T.Time = ts';
T.Data = T.Data(ix, :);
end
