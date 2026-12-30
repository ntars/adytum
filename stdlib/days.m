function d = days(x)
% DAYS  Duration of x days; a duration input yields the number of days.
if isa(x, 'duration')
  d = x.Seconds / 86400;
else
  d = duration(x * 86400);
end
end
