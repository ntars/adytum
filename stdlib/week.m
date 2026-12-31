function w = week(d)
% WEEK  Week number of year for a date.
if ischar(d) || isstring(d)
    d = datetime(char(d));
end
if isnumeric(d)
    v = datevec(d);
    y = v(1); m = v(2); da = floor(v(3));
else
    y = d.Year; m = d.Month; da = d.Day;
end
doy = floor(datenum(y, m, da)) - floor(datenum(y, 1, 1)) + 1;
w = floor((doy + weekday(datenum(y, 1, 1)) - 2) / 7) + 1;
end
