function t = timeofday(d)
% TIMEOFDAY  Duration since midnight of a datetime struct.
t = duration(d.Hour * 3600 + d.Minute * 60 + d.Second);
end
