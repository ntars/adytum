function [x, y, z] = sph2cart(az, el, r)
% SPH2CART  Convert spherical to Cartesian coordinates.
x = r .* cos(el) .* cos(az);
y = r .* cos(el) .* sin(az);
z = r .* sin(el);
end
