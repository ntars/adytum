function s = second(d)
% SECOND  Second component of a datetime struct or date string.
if ischar(d), d = datetime(d); end
s = d.Second;
end
