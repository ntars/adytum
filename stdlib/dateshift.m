function d = dateshift(t, where, unit)
% DATESHIFT  Shift a datetime to the start, end, next or previous of a time unit.
%   dateshift(t, 'start'|'end'|'next'|'previous', 'year'|'quarter'|'month'|'week'|'day'|'hour'|'minute'|'second')
if ischar(t) || isstring(t), t = datetime(char(t)); end
if nargin < 3, unit = 'day'; end
w = lower(char(where)); u = lower(char(unit));
if strcmp(w, 'calendar')
    % 'calendar' is a no-op: the date is already on a calendar boundary.
    d = t;
    return;
end
if strcmp(w, 'start')
    if strcmp(u, 'year')
        t.Month = 1; t.Day = 1; t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'quarter')
        t.Month = floor((t.Month - 1) / 3) * 3 + 1; t.Day = 1;
        t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'month')
        t.Day = 1; t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'week')
        wd = weekday(t);
        t = addtodate(t, -(wd - 1), 'day');
        t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'day')
        t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'hour')
        t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'minute')
        t.Second = 0;
    elseif strcmp(u, 'second')
    elseif strcmp(u, 'calendar')
    else
        error('Adytum:InvalidArgument', 'dateshift: unknown unit');
    end
elseif strcmp(w, 'end')
    if strcmp(u, 'year')
        t.Month = 12; t.Day = 31; t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'quarter')
        t.Month = floor((t.Month - 1) / 3) * 3 + 3;
        t.Day = eomday(t.Year, t.Month);
        t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'month')
        t.Day = eomday(t.Year, t.Month); t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'week')
        wd = weekday(t);
        t = addtodate(t, 7 - wd, 'day');
        t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'day')
        t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'hour')
        t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'minute')
        t.Second = 59;
    elseif strcmp(u, 'second')
    elseif strcmp(u, 'calendar')
    else
        error('Adytum:InvalidArgument', 'dateshift: unknown unit');
    end
elseif strcmp(w, 'next') || strcmp(w, 'previous')
    delta = 1;
    if strcmp(w, 'previous')
        delta = -1;
    end
    if strcmp(u, 'year')
        t.Year = t.Year + delta; t.Month = 1; t.Day = 1;
        t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'quarter')
        q = floor((t.Month - 1) / 3);
        t.Month = q * 3 + 1; t.Day = 1;
        t.Hour = 0; t.Minute = 0; t.Second = 0;
        t = addtodate(t, delta * 3, 'month');
    elseif strcmp(u, 'month')
        t.Day = 1; t.Hour = 0; t.Minute = 0; t.Second = 0;
        t = addtodate(t, delta, 'month');
    elseif strcmp(u, 'week')
        wd = weekday(t);
        t = addtodate(t, -(wd - 1), 'day');
        t.Hour = 0; t.Minute = 0; t.Second = 0;
        t = addtodate(t, delta * 7, 'day');
    elseif strcmp(u, 'day')
        t.Hour = 0; t.Minute = 0; t.Second = 0;
        t = addtodate(t, delta, 'day');
    elseif strcmp(u, 'hour')
        t.Minute = 0; t.Second = 0;
        t = addtodate(t, delta, 'hour');
    elseif strcmp(u, 'minute')
        t.Second = 0;
        t = addtodate(t, delta, 'minute');
    elseif strcmp(u, 'second')
        t = addtodate(t, delta, 'second');
    else
        error('Adytum:InvalidArgument', 'dateshift: unknown unit');
    end
end
d = t;
end
