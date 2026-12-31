function n = yeardays(y)
% YEARDAYS  Number of days in a year.
if eomday(y, 2) == 29
    n = 366;
else
    n = 365;
end
end
