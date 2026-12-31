function B = imoverlay(A, BW, color)
% IMOVERLAY  Burn binary mask into an image with a solid color.
if nargin < 3 || isempty(color), color = [1 0 0]; end
if max(color(:)) > 1, color = color / 255; end
if ndims(A) == 2
    A3 = zeros(size(A, 1), size(A, 2), 3);
    A3(:, :, 1) = A; A3(:, :, 2) = A; A3(:, :, 3) = A;
else
    A3 = A;
end
B = A3;
BW = logical(BW);
for k = 1:3
    ch = B(:, :, k);
    ch(BW) = color(k);
    B(:, :, k) = ch;
end
end
