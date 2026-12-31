function rad = km2rad(km, radius)
% KM2RAD  Convert distance in kilometers to angular distance in radians.
% rad = km2rad(km) uses the mean Earth radius 6371 km;
% rad = km2rad(km, radius) uses the given spherical radius in kilometers.
if nargin < 2 || isempty(radius)
    radius = 6371;
end
rad = double(km) / radius;
end
