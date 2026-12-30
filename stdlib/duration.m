function d = duration(a, b, c, e)
% DURATION  Duration (typed struct with a Seconds field).
%   duration(seconds) / duration(h,m,s) / duration(h,m,s,ms)
%   duration('HH:MM:SS')
if nargin == 0
  d = struct('Seconds', 0);
  return;
end
if nargin == 1 && (ischar(a) || isstring(a))
  s = char(a);
  parts = strsplit(s, ':');
  if numel(parts) ~= 3
    error('Adytum:InvalidArgument', 'duration: cannot parse "%s"', s);
  end
  hh = str2double(parts{1});
  mm = str2double(parts{2});
  ss = str2double(parts{3});
  if isnan(hh) || isnan(mm) || isnan(ss)
    error('Adytum:InvalidArgument', 'duration: cannot parse "%s"', s);
  end
  d = struct('Seconds', hh * 3600 + mm * 60 + ss);
  return;
end
if ~isnumeric(a)
  error('Adytum:InvalidArgument', 'duration: numeric input required');
end
if nargin == 1
  secs = a;
elseif nargin == 2
  secs = a * 3600 + b * 60;
elseif nargin == 3
  secs = a * 3600 + b * 60 + c;
else
  secs = a * 3600 + b * 60 + c + e / 1000;
end
n = numel(secs);
if n == 1
  d = struct('Seconds', secs);
else
  d = struct('Seconds', 0);
  for k = 1:n
    d(k).Seconds = secs(k);
  end
end
end
