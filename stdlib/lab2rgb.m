function RGB = lab2rgb(LAB)
% LAB2RGB  Convert CIE L*a*b* (D65) image to sRGB.
[m, n, ~] = size(LAB);
Xn = 0.95047; Yn = 1.0; Zn = 1.08883;
XYZ = zeros(m, n, 3);
for i = 1:m
    for j = 1:n
        L = LAB(i, j, 1); a = LAB(i, j, 2); b = LAB(i, j, 3);
        fy = (L + 16) / 116;
        fx = fy + a / 500;
        fz = fy - b / 200;
        XYZ(i, j, 1) = Xn * lab_inv(fx);
        XYZ(i, j, 2) = Yn * lab_inv(fy);
        XYZ(i, j, 3) = Zn * lab_inv(fz);
    end
end
RGB = xyz2rgb(XYZ);
end

function t = lab_inv(f)
if f > 6/29
    t = f^3;
else
    t = 3 * (6/29)^2 * (f - 4/29);
end
end
