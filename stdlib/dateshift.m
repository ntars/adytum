function d = dateshift(t, where, unit)
% DATESHIFT  Shift a datetime to the start or end of a time unit.
%   dateshift(t, 'start', 'year'|'month'|'day')
%   dateshift(t, 'end',   'year'|'month'|'day')
if ischar(t), t = datetime(t); end
w = lower(where); u = lower(unit);
if strcmp(w, 'start')
    if strcmp(u, 'year')
        t.Month = 1; t.Day = 1; t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'month')
        t.Day = 1; t.Hour = 0; t.Minute = 0; t.Second = 0;
    elseif strcmp(u, 'day')
        t.Hour = 0; t.Minute = 0; t.Second = 0;
    else
        error('Adytum:InvalidArgument', 'dateshift: unknown unit');
    end
elseif strcmp(w, 'end')
    if strcmp(u, 'year')
        t.Month = 12; t.Day = 31; t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'month')
        t.Day = eomday(t.Year, t.Month); t.Hour = 23; t.Minute = 59; t.Second = 59;
    elseif strcmp(u, 'day')
        t.Hour = 23; t.Minute = 59; t.Second = 59;
    else
        error('Adytum:InvalidArgument', 'dateshift: unknown unit');
    end
else
    error('Adytum:InvalidArgument', 'dateshift: unknown shift');
end
d = t;
end
