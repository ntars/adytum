function T = timetable(t, v)
% TIMETABLE  Minimal timetable struct: a time column and a data matrix.
%   T = timetable(time, data)   time may be numeric serial days or datetimes.
if nargin < 1
  T = struct('Time', [], 'Data', []);
  return;
end
t = t(:)';
if nargin < 2
  v = zeros(numel(t), 0);
end
if isvector(v)
  v = v(:);
end
T = struct('Time', t, 'Data', v);
end
