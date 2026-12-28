function s = datestr(d)
% DATESTR  Format a datetime struct using its Format field.
%   s = datestr(datetime('2026-01-02 03:04:05'))
%   Tokens: yyyy, MM, dd, HH, mm, ss (default 'yyyy-MM-dd HH:mm:ss').
if ~isstruct(d)
    error('Adytum:InvalidArgument', 'datestr: expected a datetime struct');
end
fmt = 'yyyy-MM-dd HH:mm:ss';
if isfield(d, 'Format')
    fmt = d.Format;
end
s = fmt;
s = strrep(s, 'yyyy', sprintf('%04d', d.Year));
s = strrep(s, 'MM', sprintf('%02d', d.Month));
s = strrep(s, 'dd', sprintf('%02d', d.Day));
s = strrep(s, 'HH', sprintf('%02d', d.Hour));
s = strrep(s, 'mm', sprintf('%02d', d.Minute));
s = strrep(s, 'ss', sprintf('%02d', d.Second));
end
