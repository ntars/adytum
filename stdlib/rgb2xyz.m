function XYZ = rgb2xyz(RGB)
% RGB2XYZ  Convert sRGB image to CIE XYZ (D65).
[m, n, ~] = size(RGB);
XYZ = zeros(m, n, 3);
for i = 1:m
    for j = 1:n
        r = srgb_inv(RGB(i, j, 1));
        g = srgb_inv(RGB(i, j, 2));
        b = srgb_inv(RGB(i, j, 3));
        XYZ(i, j, 1) = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
        XYZ(i, j, 2) = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
        XYZ(i, j, 3) = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b;
    end
end
end

function y = srgb_inv(c)
if c <= 0.04045
    y = c / 12.92;
else
    y = ((c + 0.055) / 1.055)^2.4;
end
end
