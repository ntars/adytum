function RGB = ycbcr2rgb(YCbCr)
% YCBCR2RGB  Convert YCbCr image to RGB color space.
if ndims(YCbCr) ~= 3 || size(YCbCr, 3) ~= 3
    error('Adytum:InvalidArgument', 'ycbcr2rgb: expected MxNx3 YCbCr image');
end
M = [65.481 128.553 24.966; -37.797 -74.203 112.0; 112.0 -93.786 -18.214];
Minv = 255 * inv(M);
Y = double(YCbCr(:, :, 1)) - 16/255;
Cb = double(YCbCr(:, :, 2)) - 128/255;
Cr = double(YCbCr(:, :, 3)) - 128/255;
[m, n] = size(Y);
V = [reshape(Y.', 1, m*n); reshape(Cb.', 1, m*n); reshape(Cr.', 1, m*n)];
O = Minv * V;
RGB = zeros(m, n, 3);
RGB(:, :, 1) = reshape(O(1, :).', n, m).';
RGB(:, :, 2) = reshape(O(2, :).', n, m).';
RGB(:, :, 3) = reshape(O(3, :).', n, m).';
end
