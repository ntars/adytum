function d = milliseconds(x)
% MILLISECONDS  Duration of x milliseconds; a duration input yields ms.
if isa(x, 'duration')
  d = x.Seconds * 1000;
else
  d = duration(x * 0.001);
end
end
