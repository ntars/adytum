function km = deg2km(deg, radius)
% DEG2KM  Convert angular distance in degrees to kilometers.
% km = deg2km(deg) uses the mean Earth radius 6371 km;
% km = deg2km(deg, radius) uses the given spherical radius in kilometers.
if nargin < 2 || isempty(radius)
    radius = 6371;
end
km = double(deg) * (pi / 180) * radius;
end
