function m = minute(d)
% MINUTE  Minute component of a datetime struct or date string.
if ischar(d), d = datetime(d); end
m = d.Minute;
end
