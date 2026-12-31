function RGB = hsv2rgb(H)
% HSV2RGB  Convert HSV image (MxNx3) to RGB.
[m, n, p] = size(H);
RGB = zeros(size(H));
for i = 1:m
    for j = 1:n
        h = H(i, j, 1) * 6;
        s = H(i, j, 2);
        v = H(i, j, 3);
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
        RGB(i, j, 1) = r + mm;
        RGB(i, j, 2) = g + mm;
        RGB(i, j, 3) = b + mm;
    end
end
end
