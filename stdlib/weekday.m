function [w, name] = weekday(d, form)
% WEEKDAY  Day of week for a datetime: 1 = Sunday ... 7 = Saturday.
if nargin < 2 || isempty(form), form = 'short'; end
if ischar(d) || isstring(d)
    d = datetime(char(d));
end
if isnumeric(d)
    v = datevec(d);
    y = v(1); m = v(2); da = floor(v(3));
else
    y = d.Year; m = d.Month; da = d.Day;
end
if m < 3
    m = m + 12;
    y = y - 1;
end
K = mod(y, 100);
J = floor(y / 100);
h = mod(da + floor(13 * (m + 1) / 5) + K + floor(K / 4) + floor(J / 4) + 5 * J, 7);
w = mod(h + 6, 7) + 1;
short_names = {'Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'};
long_names = {'Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'};
if strcmpi(char(form), 'long')
    name = long_names{w};
else
    name = short_names{w};
end
if nargout <= 1 && nargin >= 2 && (strcmpi(char(form), 'short') || strcmpi(char(form), 'long'))
    w = name;
end
end
