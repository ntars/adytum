function RGB = hsv2rgb(H)
% HSV2RGB  Convert HSV (MxNx3 or Nx3/1x3) to RGB in [0,1].
D = double(H);
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    m = sz(1); n = sz(2);
    RGB = zeros(m, n, 3);
    for i = 1:m
        for j = 1:n
            RGB(i, j, :) = hsv_to_rgb_one(D(i, j, 1), D(i, j, 2), D(i, j, 3));
        end
    end
elseif ismatrix(D) && sz(2) == 3
    RGB = zeros(sz);
    for i = 1:sz(1)
        RGB(i, :) = hsv_to_rgb_one(D(i, 1), D(i, 2), D(i, 3));
    end
else
    error('Adytum:InvalidArgument', 'hsv2rgb: expected MxNx3 or Nx3 HSV input');
end
end

function out = hsv_to_rgb_one(h0, s, v)
h = h0 * 6;
c = v * s;
x = c * (1 - abs(mod(h, 2) - 1));
mm = v - c;
if h < 1
    r = c; g = x; b = 0;
elseif h < 2
    r = x; g = c; b = 0;
elseif h < 3
    r = 0; g = c; b = x;
elseif h < 4
    r = 0; g = x; b = c;
elseif h < 5
    r = x; g = 0; b = c;
else
    r = c; g = 0; b = x;
end
out = [r + mm, g + mm, b + mm];
end
