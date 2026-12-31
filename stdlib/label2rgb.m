function RGB = label2rgb(L, map)
% LABEL2RGB  Convert label matrix to RGB image.
[m, n] = size(L);
k = max(L(:));
if k < 1, k = 1; end
if nargin < 2 || isempty(map)
    map = zeros(k, 3);
    for i = 1:k
        h = (i - 1) / max(1, k);
        map(i, :) = hsv2rgb_cat(h);
    end
end
RGB = zeros(m, n, 3);
for i = 1:m
    for j = 1:n
        lab = round(L(i, j));
        if lab < 1, lab = 1; end
        if lab > size(map, 1), lab = size(map, 1); end
        RGB(i, j, 1) = map(lab, 1);
        RGB(i, j, 2) = map(lab, 2);
        RGB(i, j, 3) = map(lab, 3);
    end
end
end

function rgb = hsv2rgb_cat(h)
h6 = h * 6;
c = 1; x = c * (1 - abs(mod(h6, 2) - 1));
if h6 < 1
    rgb = [c, x, 0];
elseif h6 < 2
    rgb = [x, c, 0];
elseif h6 < 3
    rgb = [0, c, x];
elseif h6 < 4
    rgb = [0, x, c];
elseif h6 < 5
    rgb = [x, 0, c];
else
    rgb = [c, 0, x];
end
end
