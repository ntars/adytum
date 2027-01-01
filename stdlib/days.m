function d = days(x)
% DAYS  Duration of x days; duration/calendarDuration input yields days.
if isstruct(x) && isfield(x, 'CalendarDuration') && isfield(x, 'Days')
  d = x.Days + 30 * x.Months + x.Milliseconds / 86400000;
elseif isa(x, 'duration')
  d = x.Seconds / 86400;
else
  d = duration(x * 86400);
end
end
