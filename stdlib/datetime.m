function d = datetime(s, varargin)
% DATETIME  Datetime array/struct from date strings, numeric components or datenums.
%   d = datetime('2026-01-31')
%   d = datetime("2026-01-31")             % string scalar accepted
%   d = datetime(2026, 12, 31)             % Y, M, D calendar components
%   d = datetime(2026, 12, 31, 10, 20, 30)
%   d = datetime(2020, 1, 1:3)             % vector components -> datetime array
%   d = datetime([2026 12 31])             % component vector
%   d = datetime(738000)                   % MATLAB datenum scalar
%   d = datetime('2026-01-31', 'TimeZone', 'UTC', 'Format', 'yyyy-MM-dd')
if nargin < 1
    s = 'now';
end
if isstring(s)
    if numel(s) == 1
        s = char(s);
    else
        c = cell(size(s));
        for k = 1:numel(s)
            c{k} = char(s(k));
        end
        s = c;
    end
end
tz = 'UTC';
fmt = 'dd-MMM-uuuu HH:mm:ss';
inputfmt = '';
convert_from = '';
pos = {};
k = 1;
while k <= numel(varargin)
    a = varargin{k};
    if (ischar(a) || isstring(a)) && k < numel(varargin)
        key = lower(char(a));
        if strcmp(key, 'timezone')
            tz = char(varargin{k + 1});
            k = k + 2;
            continue;
        elseif strcmp(key, 'format')
            fmt = char(varargin{k + 1});
            k = k + 2;
            continue;
        elseif strcmp(key, 'inputformat')
            inputfmt = char(varargin{k + 1});
            k = k + 2;
            continue;
        elseif strcmp(key, 'convertfrom')
            convert_from = lower(char(varargin{k + 1}));
            k = k + 2;
            continue;
        elseif strcmp(key, 'locale')
            k = k + 2;
            continue;
        end
    end
    pos{end + 1} = a;
    k = k + 1;
end
if iscell(s)
    [nr, nc] = size(s);
    if nr == 0 || nc == 0
        d = datetime('NaT');
        return;
    end
    rows = cell(1, nr);
    for r = 1:nr
        row = datetime(s{r}, varargin{:});
        for c = 2:nc
            row = [row datetime(s{r + (c - 1) * nr}, varargin{:})];
        end
        rows{r} = row;
    end
    d = rows{1};
    for r = 2:nr
        d = [d; rows{r}];
    end
    return;
end
if ~ischar(s) && ~isnumeric(s)
    error('Adytum:InvalidArgument', 'datetime: expected a date string or numeric input');
end
if isnumeric(s)
    if ~isempty(convert_from)
        d = datetime_from_converted(s, convert_from, tz, fmt);
        return;
    end
    if ~isempty(pos)
        comps = cell(1, numel(pos) + 1);
        comps{1} = double(s);
        for i = 1:numel(pos)
            comps{i + 1} = double(pos{i});
        end
        if numel(comps) < 3
            error('Adytum:InvalidArgument', 'datetime: numeric components need at least Y, M, D');
        end
        y = comps{1}; mo = comps{2}; da = comps{3};
        hh = 0; mi = 0; ss = 0;
        if numel(comps) >= 4, hh = comps{4}; end
        if numel(comps) >= 5, mi = comps{5}; end
        if numel(comps) >= 6, ss = comps{6}; end
        shape = [1 1];
        for i = 1:numel(comps)
            if numel(comps{i}) > 1
                shape = size(comps{i});
                break;
            end
        end
        y = expand_comp(y, shape);
        mo = expand_comp(mo, shape);
        da = expand_comp(da, shape);
        hh = expand_comp(hh, shape);
        mi = expand_comp(mi, shape);
        ss = expand_comp(ss, shape);
        if any(isnan(y(:))) || any(isnan(mo(:))) || any(isnan(da(:))) || ...
                any(mo(:) < 1) || any(mo(:) > 12) || any(da(:) < 1) || any(da(:) > 31)
            error('Adytum:InvalidDate', 'datetime: invalid date');
        end
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false(size(y)));
        return;
    end
    if numel(s) == 1
        [y, mo, da, hh, mi, ss] = serial_components(s);
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false);
        return;
    end
    if isvector(s) && numel(s) >= 3
        comps = s(:)';
        y = comps(1); mo = comps(2); da = comps(3);
        hh = 0; mi = 0; ss = 0;
        if numel(comps) >= 4, hh = comps(4); end
        if numel(comps) >= 5, mi = comps(5); end
        if numel(comps) >= 6, ss = comps(6); end
        if isnan(y) || isnan(mo) || isnan(da) || mo < 1 || mo > 12 || da < 1 || da > 31
            error('Adytum:InvalidDate', 'datetime: invalid date');
        end
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false);
        return;
    elseif ndims(s) == 2 && size(s, 2) >= 3
        y = s(:, 1); mo = s(:, 2); da = s(:, 3);
        hh = zeros(size(y)); mi = zeros(size(y)); ss = zeros(size(y));
        if size(s, 2) >= 4, hh = s(:, 4); end
        if size(s, 2) >= 5, mi = s(:, 5); end
        if size(s, 2) >= 6, ss = s(:, 6); end
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false(size(y)));
        return;
    else
        n = numel(s);
        y = zeros(size(s)); mo = zeros(size(s)); da = zeros(size(s));
        hh = zeros(size(s)); mi = zeros(size(s)); ss = zeros(size(s));
        for k = 1:n
            [yk, mok, dak, hhk, mik, ssk] = serial_components(s(k));
            y(k) = yk; mo(k) = mok; da(k) = dak;
            hh(k) = hhk; mi(k) = mik; ss(k) = ssk;
        end
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false(size(s)));
        return;
    end
end
ls = lower(strtrim(s));
if strcmp(ls, 'now')
    c = clock;
    d = make_datetime_array(c(1), c(2), c(3), c(4), c(5), floor(c(6)), tz, fmt, false);
    return;
elseif strcmp(ls, 'nat')
    d = make_datetime_array(0, 0, 0, 0, 0, 0, tz, fmt, true);
    return;
elseif strcmp(ls, 'today')
    c = clock;
    d = make_datetime_array(c(1), c(2), c(3), 0, 0, 0, tz, fmt, false);
    return;
end
if ~isempty(inputfmt)
    [y, mo, da, hh, mi, ss] = parse_with_format(strtrim(s), inputfmt);
    if isnan(y) || isnan(mo) || isnan(da) || mo < 1 || mo > 12 || da < 1 || da > 31
        error('Adytum:InvalidDate', 'datetime: invalid date');
    end
    d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false);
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
        d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false);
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
d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false);
end

function d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, nat)
sz = size(y);
n = numel(y);
tzc = cell(sz);
fmtc = cell(sz);
natc = cell(sz);
for k = 1:n
    tzc{k} = tz;
    fmtc{k} = fmt;
    natc{k} = nat;
end
d = struct('Year', num2cell(y), 'Month', num2cell(mo), 'Day', num2cell(da), ...
    'Hour', num2cell(hh), 'Minute', num2cell(mi), 'Second', num2cell(ss), ...
    'TimeZone', tzc, 'Format', fmtc, 'NaT', natc);
end

function c = expand_comp(v, shape)
if isscalar(v)
    c = v * ones(shape);
elseif numel(v) == prod(shape)
    c = reshape(v, shape);
else
    error('Adytum:InvalidArgument', 'datetime: numeric components must be scalar or matching size');
end
end

function d = datetime_from_converted(s, mode, tz, fmt)
n = numel(s);
y = zeros(size(s)); mo = zeros(size(s)); da = zeros(size(s));
hh = zeros(size(s)); mi = zeros(size(s)); ss = zeros(size(s));
for k = 1:n
    v = double(s(k));
    if strcmp(mode, 'datenum')
        [yk, mok, dak, hhk, mik, ssk] = serial_components(v);
    elseif strcmp(mode, 'posixtime')
        [yk, mok, dak, hhk, mik, ssk] = serial_components(v / 86400 + 719529);
    elseif strcmp(mode, 'juliandate')
        [yk, mok, dak, hhk, mik, ssk] = serial_components(v - 1721059);
    elseif strcmp(mode, 'excel')
        [yk, mok, dak, hhk, mik, ssk] = serial_components(v + 693960);
    elseif strcmp(mode, 'yyyymmdd')
        yk = floor(v / 10000);
        mok = floor(mod(v, 10000) / 100);
        dak = mod(v, 100);
        hhk = 0; mik = 0; ssk = 0;
    else
        error('Adytum:InvalidArgument', 'datetime: unsupported ConvertFrom value');
    end
    y(k) = yk; mo(k) = mok; da(k) = dak;
    hh(k) = hhk; mi(k) = mik; ss(k) = ssk;
end
d = make_datetime_array(y, mo, da, hh, mi, ss, tz, fmt, false(size(s)));
end

function [y, mo, da, hh, mi, ss] = parse_with_format(str, fmt)
y = 0; mo = 0; da = 0; hh = 0; mi = 0; ss = 0;
si = 1; fi = 1;
L = numel(fmt); S = numel(str);
while fi <= L
    ch = fmt(fi);
    if isletter(ch)
        fj = fi;
        while fj <= L && fmt(fj) == ch
            fj = fj + 1;
        end
        tok = fmt(fi:fj-1);
        n = fj - fi;
        if strcmp(tok, 'yyyy')
            [val, si] = read_num(str, si, 4);
            y = val;
        elseif strcmp(tok, 'yy')
            [val, si] = read_num(str, si, 2);
            y = 2000 + val;
        elseif strcmp(tok, 'MMMM') || strcmp(tok, 'MMM')
            if n == 3
                word = str(si:si+2);
                si = si + 3;
            else
                j = si;
                while j <= S && isletter(str(j))
                    j = j + 1;
                end
                word = str(si:j-1);
                si = j;
            end
            mo = month_num(word);
        elseif strcmp(tok, 'MM')
            [val, si] = read_num(str, si, 2);
            mo = val;
        elseif strcmp(tok, 'M')
            [val, si] = read_num(str, si, 2);
            mo = val;
        elseif strcmp(tok, 'dd')
            [val, si] = read_num(str, si, 2);
            da = val;
        elseif strcmp(tok, 'd')
            [val, si] = read_num(str, si, 2);
            da = val;
        elseif strcmp(tok, 'HH')
            [val, si] = read_num(str, si, 2);
            hh = val;
        elseif strcmp(tok, 'H')
            [val, si] = read_num(str, si, 2);
            hh = val;
        elseif strcmp(tok, 'mm')
            [val, si] = read_num(str, si, 2);
            mi = val;
        elseif strcmp(tok, 'm')
            [val, si] = read_num(str, si, 2);
            mi = val;
        elseif strcmp(tok, 'ss')
            [val, si] = read_num(str, si, 2);
            ss = val;
        elseif strcmp(tok, 's')
            [val, si] = read_num(str, si, 2);
            ss = val;
        end
        fi = fj;
    else
        if ch == ' '
            while si <= S && str(si) == ' '
                si = si + 1;
            end
        elseif si <= S && str(si) == ch
            si = si + 1;
        end
        fi = fi + 1;
    end
end
end

function [val, si] = read_num(str, si, maxlen)
S = numel(str);
j = si;
while j <= S && j - si < maxlen && ~isnan(str2double(str(j)))
    j = j + 1;
end
if j == si
    val = NaN;
else
    val = str2double(str(si:j-1));
end
si = j;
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
