function tf = isweekend(d)
% ISWEEKEND  True when date falls on Saturday or Sunday.
if ischar(d) || isstring(d)
    d = datetime(char(d));
end
if isnumeric(d)
    w = weekday(d);
else
    w = weekday(d);
end
tf = (w == 1) || (w == 7);
end
