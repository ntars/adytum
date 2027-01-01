function [y, mo, da, hh, mi, ss] = datevec(d)
% DATEVEC  [year month day hour minute second] for a datetime struct, string or datenum.
%   v = datevec(d) returns a 1x6 row vector.
%   [y,mo,da,h,mi,s] = datevec(d) returns the components separately.
if ischar(d) || isstring(d)
    d = datetime(char(d));
elseif isnumeric(d)
    d = datetime(d);
end
comp = [d.Year, d.Month, d.Day, d.Hour, d.Minute, d.Second];
if nargout <= 1
    y = comp;
else
    y = comp(1);
    mo = comp(2);
    da = comp(3);
    hh = comp(4);
    mi = comp(5);
    ss = comp(6);
end
end
