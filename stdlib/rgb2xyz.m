function XYZ = rgb2xyz(RGB)
% RGB2XYZ  Convert sRGB (MxNx3 or Nx3/1x3) to CIE XYZ (D65).
D = double(RGB);
cls = class(RGB);
if strcmp(cls, 'uint8')
    D = D / 255;
elseif strcmp(cls, 'uint16')
    D = D / 65535;
end
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    m = sz(1); n = sz(2);
    XYZ = zeros(m, n, 3);
    for i = 1:m
        for j = 1:n
            XYZ(i, j, :) = rgb_to_xyz_one(D(i, j, 1), D(i, j, 2), D(i, j, 3));
        end
    end
elseif ismatrix(D) && sz(2) == 3
    XYZ = zeros(sz);
    for i = 1:sz(1)
        XYZ(i, :) = rgb_to_xyz_one(D(i, 1), D(i, 2), D(i, 3));
    end
else
    error('Adytum:InvalidArgument', 'rgb2xyz: expected MxNx3 or Nx3 RGB input');
end
end

function out = rgb_to_xyz_one(r0, g0, b0)
r = srgb_inv(r0); g = srgb_inv(g0); b = srgb_inv(b0);
out = [0.4124564 * r + 0.3575761 * g + 0.1804375 * b, ...
       0.2126729 * r + 0.7151522 * g + 0.0721750 * b, ...
       0.0193339 * r + 0.1191920 * g + 0.9503041 * b];
end

function y = srgb_inv(c)
if c <= 0.04045
    y = c / 12.92;
else
    y = ((c + 0.055) / 1.055)^2.4;
end
end
