function s = datestr(d, fmt)
% DATESTR  Format a datetime struct (or datenum) as a date string.
%   datestr(d)                  -> 'dd-mmm-yyyy HH:MM:SS'
%   datestr(d, 'yyyy-mm-dd')    -> custom format tokens
%   datestr(d, 0/1/2/13/23/29/30/31)
if nargin < 2
    fmt = 0;
end
if isstruct(d)
    y = d.Year; mo = d.Month; da = d.Day;
    hh = d.Hour; mi = d.Minute; sec = d.Second;
elseif isnumeric(d)
    for i = 1:numel(d)
        e = datetime(d(i));
        if i == 1
            y = e.Year; mo = e.Month; da = e.Day;
            hh = e.Hour; mi = e.Minute; sec = e.Second;
        end
    end
elseif ischar(d)
    e = datetime(d);
    y = e.Year; mo = e.Month; da = e.Day;
    hh = e.Hour; mi = e.Minute; sec = e.Second;
else
    error('Adytum:InvalidArgument', 'datestr: expected a datetime struct or datenum');
end
if isnumeric(fmt)
    if fmt == 0
        fmt = 'dd-mmm-yyyy HH:MM:SS';
    elseif fmt == 1
        fmt = 'dd-mmm-yyyy';
    elseif fmt == 2
        fmt = 'mm/dd/yy';
    elseif fmt == 13
        fmt = 'HH:MM:SS';
    elseif fmt == 23
        fmt = 'mm/dd/yyyy';
    elseif fmt == 29
        fmt = 'yyyy-mm-dd';
    elseif fmt == 30
        fmt = 'yyyymmddTHHMMSS';
    elseif fmt == 31
        fmt = 'yyyy-mm-dd HH:MM:SS';
    else
        error('Adytum:InvalidArgument', 'datestr: unsupported numeric format');
    end
elseif ~ischar(fmt)
    error('Adytum:InvalidArgument', 'datestr: format must be numeric or char');
end
s = fmt;
% Tokens: longest first to avoid partial replacement.
mon_short = {'Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'};
mon_full = {'January','February','March','April','May','June','July', ...
            'August','September','October','November','December'};
day_short = {'Sun','Mon','Tue','Wed','Thu','Fri','Sat'};
day_full = {'Sunday','Monday','Tuesday','Wednesday','Thursday','Friday','Saturday'};
st = struct('Year', y, 'Month', mo, 'Day', da);
w = weekday(st);
ms = mon_short{mo};
mf = mon_full{mo};
ds = day_short{w};
df = day_full{w};
if hh < 12, ampm = 'AM'; else, ampm = 'PM'; end
uses_ampm = ~isempty(strfind(s, 'AM')) || ~isempty(strfind(s, 'PM'));
h12 = mod(hh, 12);
if h12 == 0, h12 = 12; end
s = strrep(s, 'yyyy', sprintf('%04.0f', y));
s = strrep(s, 'mmmm', mf);
s = strrep(s, 'dddd', df);
s = strrep(s, 'mmm', ms);
s = strrep(s, 'ddd', ds);
s = strrep(s, 'yy', sprintf('%02.0f', mod(y, 100)));
s = strrep(s, 'mm', sprintf('%02.0f', mo));
s = strrep(s, 'dd', sprintf('%02.0f', da));
if uses_ampm
    s = strrep(s, 'HH', sprintf('%02.0f', h12));
else
    s = strrep(s, 'HH', sprintf('%02.0f', hh));
end
s = strrep(s, 'MM', sprintf('%02.0f', mi));
ms = round((sec - floor(sec)) * 1000);
if ms >= 1000
    ms = 0;
end
s = strrep(s, 'FFF', sprintf('%03.0f', ms));
s = strrep(s, 'SS', sprintf('%02.0f', floor(sec)));
s = strrep(s, 'AM', ampm);
s = strrep(s, 'PM', ampm);
end
