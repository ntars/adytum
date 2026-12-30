function cd = calendarDuration(y, m, d, h, mn, s)
% CALENDARDURATION  Construct a calendar duration.
%   cd = calendarDuration(y, m, d) builds Months = 12*y + m, Days = d.
%   cd = calendarDuration(y, m, d, h, mn, s) adds h hours, mn minutes, s
%   seconds (converted to milliseconds).
    if nargin < 3
        error('Adytum:InvalidArgument', 'calendarDuration: expected at least (y, m, d)');
    end
    if nargin < 4, h = 0; end
    if nargin < 5, mn = 0; end
    if nargin < 6, s = 0; end
    months = 12 * y + m;
    days = d;
    ms = round((h * 3600 + mn * 60 + s) * 1000);
    cd = struct('CalendarDuration', 1, 'Months', months, 'Days', days, 'Milliseconds', ms);
end
