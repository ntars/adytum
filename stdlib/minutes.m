function d = minutes(x)
% MINUTES  Duration of x minutes; a duration input yields the minutes.
if isa(x, 'duration')
  d = x.Seconds / 60;
else
  d = duration(x * 60);
end
end
