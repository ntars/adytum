function v = datevec(d)
% DATEVEC  [year month day hour minute second] for a datetime struct, string or datenum.
if ischar(d)
    d = datetime(d);
elseif isnumeric(d)
    d = datetime(d);
end
v = [d.Year, d.Month, d.Day, d.Hour, d.Minute, d.Second];
end
