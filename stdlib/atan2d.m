function y = atan2d(y0, x)
% ATAN2D  Four-quadrant inverse tangent in degrees.
if nargin == 1
    y = atan(y0) * 180 / pi;
else
    y = atan2(y0, x) * 180 / pi;
end
end
