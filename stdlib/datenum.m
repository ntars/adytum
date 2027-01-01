function n = datenum(varargin)
% DATENUM  Serial date number (days since 0000-01-01, MATLAB convention).
%   n = datenum('2026-01-31')
%   n = datenum(datetime_struct)
%   n = datenum(Y, M, D[, H, MI, S])
if numel(varargin) == 1
    a = varargin{1};
    if ischar(a)
        d = datetime(a);
        n = datenum(d.Year, d.Month, d.Day, d.Hour, d.Minute, d.Second);
        return;
    elseif isstruct(a)
        y = a.Year; mo = a.Month; da = a.Day;
        hh = a.Hour; mi = a.Minute; ss = a.Second;
        n = datenum(y, mo, da, hh, mi, ss);
        return;
    end
    error('Adytum:InvalidArgument', 'datenum: expected a date string, struct or numeric date parts');
end
y = varargin{1}; m = varargin{2}; da = varargin{3};
hh = 0; mi = 0; ss = 0;
if numel(varargin) >= 4, hh = varargin{4}; end
if numel(varargin) >= 5, mi = varargin{5}; end
if numel(varargin) >= 6, ss = varargin{6}; end
if m <= 2
    y = y - 1;
    m = m + 12;
end
A = floor(y / 100);
B = 2 - A + floor(A / 4);
jd = floor(365.25 * (y + 4716)) + floor(30.6001 * (m + 1)) + da + B - 1524.5;
n = jd - 1721058.5 + (hh + mi / 60 + ss / 3600) / 24;
end
