function s = second(d)
% SECOND  Second component of a datetime, duration or date string.
if ischar(d), d = datetime(d); end
if isstruct(d) && isfield(d, 'Seconds')
    v = d.Seconds;
    if iscell(v), v = cell2mat(v); end
    s = mod(double(v), 60);
    return;
end
s = d.Second;
end
