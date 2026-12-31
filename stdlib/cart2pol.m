function [th, r] = cart2pol(x, y, z)
% CART2POL  Convert Cartesian to polar/cylindrical coordinates.
if nargin < 3
    th = atan2(y, x);
    r = sqrt(x.^2 + y.^2);
else
    th = atan2(y, x);
    r = sqrt(x.^2 + y.^2);
    if nargout <= 2
        th = [th; z];
    end
end
end
