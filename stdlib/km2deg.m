function deg = km2deg(km, radius)
% KM2DEG  Convert distance in kilometers to angular distance in degrees.
% deg = km2deg(km) uses the mean Earth radius 6371 km;
% deg = km2deg(km, radius) uses the given spherical radius in kilometers.
if nargin < 2 || isempty(radius)
    radius = 6371;
end
deg = double(km) / radius * (180 / pi);
end
