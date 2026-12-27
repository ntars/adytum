function d = tzoffset(t)
% TZOFFSET  Fixed UTC offset (duration struct) for a datetime TimeZone.
%   d = tzoffset(datetime('2026-01-01', 'TimeZone', 'Asia/Shanghai'))
%   Returns a struct with a Seconds field. Offsets are fixed (no DST rules):
%   UTC/GMT/London 0, Berlin 3600, Shanghai 28800, Tokyo 32400,
%   Kolkata 19800, New York -18000, Los Angeles -28800.
tz = 'UTC';
if isstruct(t) && isfield(t, 'TimeZone')
    tz = t.TimeZone;
end
offsets = { 'UTC', 0; 'GMT', 0; 'Europe/London', 0; 'Europe/Berlin', 3600; ...
    'Asia/Shanghai', 28800; 'Asia/Tokyo', 32400; 'Asia/Kolkata', 19800; ...
    'America/New_York', -18000; 'America/Los_Angeles', -28800 };
sec = 0;
for k = 1:size(offsets, 1)
    if strcmpi(tz, offsets{k, 1})
        sec = offsets{k, 2};
        break
    end
end
d = struct('Seconds', sec);
end
