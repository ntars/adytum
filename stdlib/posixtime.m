function s = posixtime(d)
% POSIXTIME  Seconds since 1970-01-01 00:00:00 (Unix time).
s = (datenum(d) - datenum('1970-01-01')) * 86400;
end
