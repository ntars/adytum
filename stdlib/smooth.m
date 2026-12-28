function ys = smooth(y, span)
% SMOOTH  Moving-average smoothing (span points, default 5).
if nargin < 2
    span = 5;
end
ys = movmean(y, span);
end
