function a = bwarea(BW)
% BWAREA  Area (count of nonzero pixels) of a binary image.
a = sum(double(BW(:)));
end
