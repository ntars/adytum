function d = hours(x)
% HOURS  Duration of x hours; a duration input yields the number of hours.
if isa(x, 'duration')
  d = x.Seconds / 3600;
else
  d = duration(x * 3600);
end
end
