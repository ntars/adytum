function [x, y, z] = pol2cart(th, r, z)
% POL2CART  Convert polar/cylindrical to Cartesian coordinates.
if nargin < 3
    x = r .* cos(th);
    y = r .* sin(th);
else
    x = r .* cos(th);
    y = r .* sin(th);
    z = z;
end
end
