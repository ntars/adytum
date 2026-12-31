function LAB = rgb2lab(RGB)
% RGB2LAB  Convert sRGB image to CIE L*a*b* (D65).
XYZ = rgb2xyz(RGB);
[m, n, ~] = size(XYZ);
LAB = zeros(m, n, 3);
Xn = 0.95047; Yn = 1.0; Zn = 1.08883;
for i = 1:m
    for j = 1:n
        fx = lab_f(XYZ(i, j, 1) / Xn);
        fy = lab_f(XYZ(i, j, 2) / Yn);
        fz = lab_f(XYZ(i, j, 3) / Zn);
        LAB(i, j, 1) = 116 * fy - 16;
        LAB(i, j, 2) = 500 * (fx - fy);
        LAB(i, j, 3) = 200 * (fy - fz);
    end
end
end

function f = lab_f(t)
if t > 0.008856
    f = t^(1/3);
else
    f = 7.787 * t + 16/116;
end
end
