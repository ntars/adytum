function km = rad2km(rad, radius)
% RAD2KM  Convert angular distance in radians to kilometers.
% km = rad2km(rad) uses the mean Earth radius 6371 km;
% km = rad2km(rad, radius) uses the given spherical radius in kilometers.
if nargin < 2 || isempty(radius)
    radius = 6371;
end
km = double(rad) * radius;
end
