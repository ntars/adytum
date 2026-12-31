function [az, el, r] = cart2sph(x, y, z)
% CART2SPH  Convert Cartesian to spherical coordinates (azimuth, elevation, radius).
r = sqrt(x.^2 + y.^2 + z.^2);
az = atan2(y, x);
el = atan2(z, sqrt(x.^2 + y.^2));
end
