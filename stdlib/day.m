function d = day(dt)
% DAY  Day-of-month component of a datetime struct or date string.
if ischar(dt), dt = datetime(dt); end
d = dt.Day;
end
