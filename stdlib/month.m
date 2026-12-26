function m = month(d)
% MONTH  Month component of a datetime struct or date string.
if ischar(d), d = datetime(d); end
m = d.Month;
end
