function [Gmag, Gdir] = imgradient(A, method)
% IMGRADIENT  Gradient magnitude and direction (degrees).
if nargin < 2, method = 'sobel'; end
[Gx, Gy] = imgradientxy(A);
Gmag = sqrt(Gx.^2 + Gy.^2);
Gdir = atan2(Gy, Gx) * 180 / pi;
end
