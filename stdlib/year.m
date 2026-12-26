function y = year(d)
% YEAR  Year component of a datetime struct or date string.
if ischar(d), d = datetime(d); end
y = d.Year;
end
