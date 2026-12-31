function tf = iscalendarDuration(c)
% ISCALENDARDURATION  True when c is a calendarDuration descriptor.
tf = isstruct(c) && isfield(c, 'CalendarDuration');
end
