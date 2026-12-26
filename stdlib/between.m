function b = between(a, c)
% BETWEEN  Time difference between two datetimes (duration struct, seconds).
if ischar(a), a = datetime(a); end
if ischar(c), c = datetime(c); end
secs = (datenum(c) - datenum(a)) * 86400;
b = struct('Seconds', secs);
end
