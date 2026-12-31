function H = rgb2hsv(RGB)
% RGB2HSV  Convert RGB (MxNx3 or Nx3/1x3) to HSV in [0,1].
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
    H = zeros(m, n, 3);
    for i = 1:m
        for j = 1:n
            hsv = rgb_to_hsv_one(D(i, j, 1), D(i, j, 2), D(i, j, 3));
            H(i, j, :) = hsv;
        end
    end
elseif ismatrix(D) && sz(2) == 3
    H = zeros(sz);
    for i = 1:sz(1)
        H(i, :) = rgb_to_hsv_one(D(i, 1), D(i, 2), D(i, 3));
    end
else
    error('Adytum:InvalidArgument', 'rgb2hsv: expected MxNx3 or Nx3 RGB input');
end
end

function out = rgb_to_hsv_one(r, g, b)
mx = max([r, g, b]);
mn = min([r, g, b]);
d = mx - mn;
v = mx;
if mx == 0, s = 0; else s = d / mx; end
if d == 0
    h = 0;
elseif mx == r
    h = (g - b) / d;
    if h < 0, h = h + 6; end
elseif mx == g
    h = (b - r) / d + 2;
else
    h = (r - g) / d + 4;
end
out = [h / 6, s, v];
end
