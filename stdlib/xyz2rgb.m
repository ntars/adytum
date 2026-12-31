function RGB = xyz2rgb(XYZ)
% XYZ2RGB  Convert CIE XYZ (D65) to sRGB (MxNx3 or Nx3/1x3).
M = [0.4124564 0.3575761 0.1804375; 0.2126729 0.7151522 0.0721750; 0.0193339 0.1191920 0.9503041];
Minv = inv(M);
D = double(XYZ);
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    m = sz(1); n = sz(2);
    RGB = zeros(m, n, 3);
    for i = 1:m
        for j = 1:n
            v = Minv * [D(i, j, 1); D(i, j, 2); D(i, j, 3)];
            RGB(i, j, :) = [srgb_fwd(v(1)), srgb_fwd(v(2)), srgb_fwd(v(3))];
        end
    end
elseif ismatrix(D) && sz(2) == 3
    RGB = zeros(sz);
    for i = 1:sz(1)
        v = Minv * [D(i, 1); D(i, 2); D(i, 3)];
        RGB(i, :) = [srgb_fwd(v(1)), srgb_fwd(v(2)), srgb_fwd(v(3))];
    end
else
    error('Adytum:InvalidArgument', 'xyz2rgb: expected MxNx3 or Nx3 XYZ input');
end
end

function y = srgb_fwd(c)
if c <= 0.0031308
    y = 12.92 * c;
else
    y = 1.055 * c^(1/2.4) - 0.055;
end
end
