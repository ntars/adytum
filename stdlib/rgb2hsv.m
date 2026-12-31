function H = rgb2hsv(RGB)
% RGB2HSV  Convert RGB image (MxNx3, [0,1]) to HSV.
[m, n, p] = size(RGB);
H = zeros(size(RGB));
for i = 1:m
    for j = 1:n
        r = double(RGB(i, j, 1));
        g = double(RGB(i, j, 2));
        b = double(RGB(i, j, 3));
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
        H(i, j, 1) = h / 6;
        H(i, j, 2) = s;
        H(i, j, 3) = v;
    end
end
end
