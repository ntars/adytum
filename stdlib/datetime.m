function d = datetime(s, varargin)
% DATETIME  Datetime struct from a date string.
%   d = datetime('2026-01-31')
%   d = datetime('2026-01-31', 'TimeZone', 'UTC')
%   d = datetime('2026-01-31 12:30:45')
%   d = datetime('31-Jan-2026')
%   d = datetime('now') / datetime('today')
if nargin < 1
    s = 'now';
end
if iscell(s)
    d = [];
    for k = 1:numel(s)
        e = datetime(s{k}, varargin{:});
        if k == 1
            d = e;
        else
            d(k) = e;
        end
    end
    return
end
if ~ischar(s) && ~isnumeric(s)
    error('Adytum:InvalidArgument', 'datetime: expected a date string or serial number');
end
tz = 'UTC';
fmt = 'yyyy-MM-dd HH:mm:ss';
k = 1;
while k + 1 <= numel(varargin)
    if ischar(varargin{k}) && strcmpi(varargin{k}, 'TimeZone')
        tz = varargin{k + 1};
    elseif ischar(varargin{k}) && strcmpi(varargin{k}, 'Format')
        fmt = varargin{k + 1};
    end
    k = k + 2;
end
if isnumeric(s)
    [y, mo, da, hh, mi, ss] = serial_components(s);
    d = struct('Year', y, 'Month', mo, 'Day', da, ...
        'Hour', hh, 'Minute', mi, 'Second', ss, 'TimeZone', tz, 'Format', fmt, 'NaT', false);
    return;
end
ls = lower(strtrim(s));
if strcmp(ls, 'now')
    c = clock;
    d = struct('Year', c(1), 'Month', c(2), 'Day', c(3), ...
        'Hour', c(4), 'Minute', c(5), 'Second', floor(c(6)), 'TimeZone', tz, 'Format', fmt, 'NaT', false);
    return;
elseif strcmpi(ls, 'nat')
    d = struct('Year', 0, 'Month', 0, 'Day', 0, ...
        'Hour', 0, 'Minute', 0, 'Second', 0, 'TimeZone', tz, 'Format', fmt, 'NaT', true);
    return;
elseif strcmp(ls, 'today')
    c = clock;
    d = struct('Year', c(1), 'Month', c(2), 'Day', c(3), ...
        'Hour', 0, 'Minute', 0, 'Second', 0, 'TimeZone', tz, 'Format', fmt, 'NaT', false);
    return;
end
parts = strsplit(strtrim(s), ' ');
datepart = parts{1};
hh = 0; mi = 0; ss = 0;
if numel(parts) >= 2
    tp = strsplit(parts{2}, ':');
    hh = str2double(tp{1});
    if numel(tp) >= 2, mi = str2double(tp{2}); end
    if numel(tp) >= 3, ss = str2double(tp{3}); end
end
dp = strsplit(datepart, '-');
if numel(dp) ~= 3
    error('Adytum:InvalidDate', 'datetime: unrecognized date string');
end
if numel(dp{1}) == 4
    y = str2double(dp{1});
    mo = str2double(dp{2});
    da = str2double(dp{3});
else
    da = str2double(dp{1});
    mo = month_num(dp{2});
    y = str2double(dp{3});
end
if isnan(y) || isnan(mo) || isnan(da) || mo < 1 || mo > 12 || da < 1 || da > 31
    error('Adytum:InvalidDate', 'datetime: invalid date');
end
d = struct('Year', y, 'Month', mo, 'Day', da, ...
    'Hour', hh, 'Minute', mi, 'Second', ss, 'TimeZone', tz, 'Format', fmt, 'NaT', false);
end

function m = month_num(name)
names = {'jan','feb','mar','apr','may','jun','jul','aug','sep','oct','nov','dec'};
m = 0;
for k = 1:12
    if strcmpi(name, names{k})
        m = k;
        return;
    end
end
error('Adytum:InvalidDate', 'datetime: unknown month name');
end

function [y, mo, da, hh, mi, ss] = serial_components(n)
% Inverse of datenum: serial day number -> components.
n = double(n);
dn = floor(n);
secs = round((n - dn) * 86400);
hh = floor(secs / 3600);
mi = floor((secs - hh * 3600) / 60);
ss = secs - hh * 3600 - mi * 60;
L = dn + 1721059;
alpha = floor((L - 1867216.25) / 36524.25);
A = L + 1 + alpha - floor(alpha / 4);
B = A + 1524;
C = floor((B - 122.1) / 365.25);
D = floor(365.25 * C);
E = floor((B - D) / 30.6001);
da = B - D - floor(30.6001 * E);
if E < 14
    mo = E - 1;
else
    mo = E - 13;
end
if mo > 2
    y = C - 4716;
else
    y = C - 4715;
end
end
