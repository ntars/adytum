function YUV = rgb2yuv(RGB)
% RGB2YUV  Convert RGB values to YUV color space (BT.601 full range).
% Accepts MxNx3 RGB images or Nx3 color lists.
Yr = [0.299 0.587 0.114];
M = [Yr; ...
     -0.492111 * 0.299, -0.492111 * 0.587, 0.492111 * (1 - 0.114); ...
     0.877283 * (1 - 0.299), -0.877283 * 0.587, -0.877283 * 0.114];
D = double(RGB);
if ndims(D) == 3 && size(D, 3) == 3
    [m, n, ~] = size(D);
    V = [reshape(D(:, :, 1).', 1, m*n); reshape(D(:, :, 2).', 1, m*n); reshape(D(:, :, 3).', 1, m*n)];
    O = M * V;
    YUV = zeros(m, n, 3);
    YUV(:, :, 1) = reshape(O(1, :).', n, m).';
    YUV(:, :, 2) = reshape(O(2, :).', n, m).';
    YUV(:, :, 3) = reshape(O(3, :).', n, m).';
elseif ismatrix(D) && size(D, 2) == 3
    YUV = D * M.';
else
    error('Adytum:InvalidArgument', 'rgb2yuv: expected MxNx3 image or Nx3 array');
end
end
