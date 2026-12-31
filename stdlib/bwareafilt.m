function B = bwareafilt(BW, range)
% BWAREAOPTFILT  Keep connected components whose area lies in range.
if numel(range) == 1
    lo = range(1); hi = range(1);
else
    lo = range(1); hi = range(2);
end
CC = bwconncomp(BW, 8);
[m, n] = size(BW);
B = false(m, n);
for k = 1:CC.NumObjects
    pix = CC.PixelIdxList{k};
    a = numel(pix);
    if a >= lo && a <= hi
        B(pix) = true;
    end
end
end
