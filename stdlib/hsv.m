function map = hsv(m)
% HSV  Hue-saturation-value colormap cycling through red, yellow, green,
% cyan, blue, magenta.
if nargin < 1 || isempty(m)
    m = 64;
end
if m < 1 || m ~= fix(m)
    error('Adytum:InvalidArgument', 'hsv: m must be a positive integer');
end
map = zeros(m, 3);
for i = 1:m
    h = (i - 1) / m * 6;
    x = 1 - abs(mod(h, 2) - 1);
    if h < 1
        r = 1; g = x; b = 0;
    elseif h < 2
        r = x; g = 1; b = 0;
    elseif h < 3
        r = 0; g = 1; b = x;
    elseif h < 4
        r = 0; g = x; b = 1;
    elseif h < 5
        r = x; g = 0; b = 1;
    else
        r = 1; g = 0; b = x;
    end
    map(i, :) = [r g b];
end
end
