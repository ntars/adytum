function RGB = xyz2rgb(XYZ)
% XYZ2RGB  Convert CIE XYZ (D65) to sRGB image.
M = [0.4124564 0.3575761 0.1804375; 0.2126729 0.7151522 0.0721750; 0.0193339 0.1191920 0.9503041];
Minv = inv(M);
[m, n, ~] = size(XYZ);
RGB = zeros(m, n, 3);
for i = 1:m
    for j = 1:n
        v = Minv * [XYZ(i, j, 1); XYZ(i, j, 2); XYZ(i, j, 3)];
        RGB(i, j, 1) = srgb_fwd(v(1));
        RGB(i, j, 2) = srgb_fwd(v(2));
        RGB(i, j, 3) = srgb_fwd(v(3));
    end
end
end

function y = srgb_fwd(c)
if c <= 0.0031308
    y = 12.92 * c;
else
    y = 1.055 * c^(1/2.4) - 0.055;
end
end
