function BW2 = bwareaopen(BW, P)
% BWAREAOPEN  Remove connected components smaller than P pixels.
if nargin < 2, P = 2; end
CC = bwconncomp(BW, 8);
B = false(size(BW));
for k = 1:CC.NumObjects
    pix = CC.PixelIdxList{k};
    if numel(pix) >= P
        B(pix) = true;
    end
end
BW2 = B;
end
