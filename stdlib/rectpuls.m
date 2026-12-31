function y = rectpuls(t, w)
% RECTPULS  Rectangular pulse of width w centered at zero.
% y = rectpuls(t) uses w = 1; y = 1 for -w/2 <= t < w/2 and 0 elsewhere.
if nargin < 2 || isempty(w)
    w = 1;
end
if w <= 0
    error('Adytum:InvalidArgument', 'rectpuls: width w must be positive');
end
y = zeros(size(t));
y(t >= -w/2 & t < w/2) = 1;
end
