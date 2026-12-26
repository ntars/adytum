function h = hour(d)
% HOUR  Hour component of a datetime struct or date string.
if ischar(d), d = datetime(d); end
h = d.Hour;
end
