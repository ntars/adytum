function h = hour(d)
% HOUR  Hour component of a datetime, duration or date string.
if ischar(d), d = datetime(d); end
if isstruct(d) && isfield(d, 'Seconds')
    s = d.Seconds;
    if iscell(s), s = cell2mat(s); end
    h = floor(double(s) / 3600);
    return;
end
h = d.Hour;
end
