function n = eomday(y, m)
% EOMDAY  Number of days in month m of year y (leap-aware).
mdays = [31 28 31 30 31 30 31 31 30 31 30 31];
n = mdays(m);
if m == 2 && (mod(y, 4) == 0 && (mod(y, 100) ~= 0 || mod(y, 400) == 0))
    n = 29;
end
end
