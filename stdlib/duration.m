function d = duration(h, m, s)
% DURATION  Duration struct with a Seconds field.
%   duration(seconds)
%   duration(hours, minutes, seconds)
%   duration(hours, minutes)
if nargin == 1
    d = struct('Seconds', h);
elseif nargin == 2
    d = struct('Seconds', h * 3600 + m * 60);
else
    d = struct('Seconds', h * 3600 + m * 60 + s);
end
end
