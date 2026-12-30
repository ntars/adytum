function d = seconds(x)
% SECONDS  Duration of x seconds; a duration input yields the seconds.
if isa(x, 'duration')
  d = x.Seconds;
else
  d = duration(x * 1);
end
end
