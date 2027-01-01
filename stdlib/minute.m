function m = minute(d)
% MINUTE  Minute component of a datetime, duration or date string.
if ischar(d), d = datetime(d); end
if isstruct(d) && isfield(d, 'Seconds')
    s = d.Seconds;
    if iscell(s), s = cell2mat(s); end
    m = floor(mod(double(s), 3600) / 60);
    return;
end
m = d.Minute;
end
