function B = imtranslate(A, shift)
% IMTRANSLATE  Translate image by [tx ty] using nearest-neighbour affine warp.
if numel(shift) < 2, shift = [shift(1) 0]; end
tx = shift(1); ty = shift(2);
B = imwarp(A, affine2d([1 0 tx; 0 1 ty; 0 0 1]));
end
