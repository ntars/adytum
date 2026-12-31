function y = tripuls(t, w, s)
% TRIPULS  Triangular pulse of width w centered at zero with skew s.
% y = tripuls(t) uses w = 1, s = 0. The support is [-w/2, w/2] and the
% peak is at t = s*w/2, with y = 1 at the peak.
if nargin < 2 || isempty(w)
    w = 1;
end
if nargin < 3 || isempty(s)
    s = 0;
end
if w <= 0
    error('Adytum:InvalidArgument', 'tripuls: width w must be positive');
end
if abs(s) > 1
    error('Adytum:InvalidArgument', 'tripuls: skew s must lie in [-1, 1]');
end
y = zeros(size(t));
t = double(t);
if s == 1
    m = t >= -w/2 & t <= w/2;
    y(m) = (t(m) + w/2) / w;
elseif s == -1
    m = t >= -w/2 & t <= w/2;
    y(m) = (w/2 - t(m)) / w;
else
    t0 = s * w / 2;
    rise = (t + w/2) / (t0 + w/2);
    fall = (w/2 - t) / (w/2 - t0);
    y = max(0, min(rise, fall));
end
end
