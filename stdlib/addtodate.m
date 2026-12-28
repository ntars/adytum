function dt = addtodate(d, q, interval)
% ADDTODATE  Add q units of interval to a datetime struct.
%   Intervals: 'year', 'month', 'day', 'hour', 'minute', 'second'.
if nargin < 3
    interval = 'day';
end
iv = lower(interval);
if strcmp(iv, 'year')
    dt = d;
    dt.Year = dt.Year + q;
    dt.Day = min(dt.Day, eomday(dt.Year, dt.Month));
    return;
end
if strcmp(iv, 'month')
    dt = d;
    m = dt.Month + q;
    y = floor((m - 1) / 12);
    dt.Year = dt.Year + y;
    dt.Month = m - 12 * y;
    dt.Day = min(dt.Day, eomday(dt.Year, dt.Month));
    return;
end
if strcmp(iv, 'hour')
    scale = 1 / 24;
elseif strcmp(iv, 'minute')
    scale = 1 / 1440;
elseif strcmp(iv, 'second')
    scale = 1 / 86400;
else
    scale = 1;
end
dt = datetime(datenum(d) + q * scale);
dt.Format = d.Format;
dt.TimeZone = d.TimeZone;
end
