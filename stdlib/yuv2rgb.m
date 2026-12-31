function RGB = yuv2rgb(YUV)
% YUV2RGB  Convert YUV values to RGB color space (inverse of rgb2yuv).
% Accepts MxNx3 YUV images or Nx3 color lists.
Yr = [0.299 0.587 0.114];
M = [Yr; ...
     -0.492111 * 0.299, -0.492111 * 0.587, 0.492111 * (1 - 0.114); ...
     0.877283 * (1 - 0.299), -0.877283 * 0.587, -0.877283 * 0.114];
Minv = inv(M);
D = double(YUV);
if ndims(D) == 3 && size(D, 3) == 3
    [m, n, ~] = size(D);
    V = [reshape(D(:, :, 1).', 1, m*n); reshape(D(:, :, 2).', 1, m*n); reshape(D(:, :, 3).', 1, m*n)];
    O = Minv * V;
    RGB = zeros(m, n, 3);
    RGB(:, :, 1) = reshape(O(1, :).', n, m).';
    RGB(:, :, 2) = reshape(O(2, :).', n, m).';
    RGB(:, :, 3) = reshape(O(3, :).', n, m).';
elseif ismatrix(D) && size(D, 2) == 3
    RGB = D * Minv.';
else
    error('Adytum:InvalidArgument', 'yuv2rgb: expected MxNx3 image or Nx3 array');
end
end
