function B = imclearborder(BW)
% IMCLEARBORDER  Remove connected components touching the image border.
BW = logical(BW);
[m, n] = size(BW);
CC = bwconncomp(BW, 8);
B = BW;
for k = 1:CC.NumObjects
    pix = CC.PixelIdxList{k};
    touch = false;
    for j = 1:numel(pix)
        idx = pix(j) - 1;
        r = mod(idx, m) + 1;
        c = floor(idx / m) + 1;
        if r == 1 || r == m || c == 1 || c == n
            touch = true;
        end
    end
    if touch
        B(pix) = false;
    end
end
end
