function w = weekday(d)
% WEEKDAY  Day of week for a datetime: 1 = Sunday ... 7 = Saturday.
if ischar(d) || isstring(d)
    d = datetime(char(d));
end
if isnumeric(d)
    v = datevec(d);
    y = v(1); m = v(2); da = floor(v(3));
else
    y = d.Year; m = d.Month; da = d.Day;
end
if m < 3
    m = m + 12;
    y = y - 1;
end
K = mod(y, 100);
J = floor(y / 100);
h = mod(da + floor(13 * (m + 1) / 5) + K + floor(K / 4) + floor(J / 4) + 5 * J, 7);
w = mod(h + 6, 7) + 1;
end
