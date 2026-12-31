function d = datetime(s, varargin)
% DATETIME  Datetime struct from date strings, numeric date vectors, or datenums.
%   d = datetime('2026-01-31')
%   d = datetime(2026, 12, 31)             % Y, M, D calendar components
%   d = datetime(2026, 12, 31, 10, 20, 30)
%   d = datetime([2026 12 31])             % component vector
%   d = datetime(738000)                   % MATLAB datenum scalar
%   d = datetime('2026-01-31', 'TimeZone', 'UTC', 'Format', 'yyyy-MM-dd')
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
    error('Adytum:InvalidArgument', 'datetime: expected a date string or numeric input');
end
% Separate Name-Value pairs from positional numeric arguments.
tz = 'UTC';
fmt = 'yyyy-MM-dd HH:mm:ss';
pos = {};
k = 1;
while k <= numel(varargin)
    a = varargin{k};
    if ischar(a) && k < numel(varargin) && ...
            (strcmpi(a, 'TimeZone') || strcmpi(a, 'Format') || ...
             strcmpi(a, 'InputFormat') || strcmpi(a, 'Locale'))
        if strcmpi(a, 'TimeZone')
            tz = varargin{k + 1};
        elseif strcmpi(a, 'Format')
            fmt = varargin{k + 1};
        end
        k = k + 2;
    else
        pos{end + 1} = a;
        k = k + 1;
    end
end
if isnumeric(s)
    if numel(s) >= 3 && isempty(pos)
        comps = s(:)';
    elseif numel(pos) >= 2
        pn = zeros(1, numel(pos));
        for i = 1:numel(pos)
            pn(i) = double(pos{i});
        end
        comps = [double(s(:))', pn];
    elseif numel(s) == 1 && isempty(pos)
        [y, mo, da, hh, mi, ss] = serial_components(s);
        d = struct('Year', y, 'Month', mo, 'Day', da, ...
            'Hour', hh, 'Minute', mi, 'Second', ss, ...
            'TimeZone', tz, 'Format', fmt, 'NaT', false);
        return;
    else
        error('Adytum:InvalidArgument', 'datetime: invalid numeric date arguments');
    end
    if numel(comps) < 3
        error('Adytum:InvalidArgument', 'datetime: numeric components need at least Y, M, D');
    end
    y = comps(1); mo = comps(2); da = comps(3);
    hh = 0; mi = 0; ss = 0;
    if numel(comps) >= 4, hh = comps(4); end
    if numel(comps) >= 5, mi = comps(5); end
    if numel(comps) >= 6, ss = comps(6); end
    if y < 100
        % MATLAB keeps small years as given for datetime(Y,M,D) (not datenum shift).
    end
    if isnan(y) || isnan(mo) || isnan(da) || mo < 1 || mo > 12 || da < 1 || da > 31
        error('Adytum:InvalidDate', 'datetime: invalid date');
    end
    d = struct('Year', y, 'Month', mo, 'Day', da, ...
        'Hour', hh, 'Minute', mi, 'Second', ss, ...
        'TimeZone', tz, 'Format', fmt, 'NaT', false);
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
    dp2 = strsplit(datepart, '/');
    if numel(dp2) == 3
        mo = str2double(dp2{1}); da = str2double(dp2{2}); y = str2double(dp2{3});
        if y < 100, y = 2000 + y; end
        if mo < 1 || mo > 12 || da < 1 || da > 31
            error('Adytum:InvalidDate', 'datetime: invalid date');
        end
        d = struct('Year', y, 'Month', mo, 'Day', da, ...
            'Hour', hh, 'Minute', mi, 'Second', ss, ...
            'TimeZone', tz, 'Format', fmt, 'NaT', false);
        return;
    end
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
