function LAB = rgb2lab(RGB)
% RGB2LAB  Convert sRGB (MxNx3 or Nx3/1x3) to CIE L*a*b* (D65).
XYZ = rgb2xyz(RGB);
Xn = 0.95047; Yn = 1.0; Zn = 1.08883;
sz = size(XYZ);
if ndims(XYZ) == 3 && sz(3) == 3
    m = sz(1); n = sz(2);
    LAB = zeros(m, n, 3);
    for i = 1:m
        for j = 1:n
            LAB(i, j, :) = xyz_to_lab_one(XYZ(i, j, 1), XYZ(i, j, 2), XYZ(i, j, 3), Xn, Yn, Zn);
        end
    end
elseif ismatrix(XYZ) && sz(2) == 3
    LAB = zeros(sz);
    for i = 1:sz(1)
        LAB(i, :) = xyz_to_lab_one(XYZ(i, 1), XYZ(i, 2), XYZ(i, 3), Xn, Yn, Zn);
    end
else
    error('Adytum:InvalidArgument', 'rgb2lab: expected MxNx3 or Nx3 RGB input');
end
end

function out = xyz_to_lab_one(x, y, z, Xn, Yn, Zn)
fx = lab_f(x / Xn); fy = lab_f(y / Yn); fz = lab_f(z / Zn);
out = [116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)];
end

function f = lab_f(t)
if t > 0.008856
    f = t^(1/3);
else
    f = 7.787 * t + 16/116;
end
end
