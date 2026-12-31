function RGB = lab2rgb(LAB)
% LAB2RGB  Convert CIE L*a*b* (D65) (MxNx3 or Nx3/1x3) to sRGB.
Xn = 0.95047; Yn = 1.0; Zn = 1.08883;
D = double(LAB);
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    XYZ = zeros(sz);
    for i = 1:sz(1)
        for j = 1:sz(2)
            XYZ(i, j, :) = lab_to_xyz_one(D(i, j, 1), D(i, j, 2), D(i, j, 3), Xn, Yn, Zn);
        end
    end
elseif ismatrix(D) && sz(2) == 3
    XYZ = zeros(sz);
    for i = 1:sz(1)
        XYZ(i, :) = lab_to_xyz_one(D(i, 1), D(i, 2), D(i, 3), Xn, Yn, Zn);
    end
else
    error('Adytum:InvalidArgument', 'lab2rgb: expected MxNx3 or Nx3 LAB input');
end
RGB = xyz2rgb(XYZ);
end

function out = lab_to_xyz_one(L, a, b, Xn, Yn, Zn)
fy = (L + 16) / 116;
fx = fy + a / 500;
fz = fy - b / 200;
out = [Xn * lab_inv(fx), Yn * lab_inv(fy), Zn * lab_inv(fz)];
end

function t = lab_inv(f)
if f > 6/29
    t = f^3;
else
    t = 3 * (6/29)^2 * (f - 4/29);
end
end
