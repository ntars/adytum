function RGB = ycbcr2rgb(YCbCr)
% YCBCR2RGB  Convert YCbCr (MxNx3 or Nx3/1x3) to RGB.
D = double(YCbCr);
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    Y = D(:, :, 1); Cb = D(:, :, 2); Cr = D(:, :, 3);
elseif ismatrix(D) && sz(2) == 3
    Y = D(:, 1); Cb = D(:, 2); Cr = D(:, 3);
else
    error('Adytum:InvalidArgument', 'ycbcr2rgb: expected MxNx3 or Nx3 YCbCr input');
end
M = [65.481 128.553 24.966; -37.797 -74.203 112.0; 112.0 -93.786 -18.214];
Minv = 255 * inv(M);
Y2 = Y - 16/255; Cb2 = Cb - 128/255; Cr2 = Cr - 128/255;
if ndims(D) == 3
    [m, n] = size(Y2);
    V = [reshape(Y2.', 1, m*n); reshape(Cb2.', 1, m*n); reshape(Cr2.', 1, m*n)];
    O = Minv * V;
    RGB = zeros(m, n, 3);
    RGB(:, :, 1) = reshape(O(1, :).', n, m).';
    RGB(:, :, 2) = reshape(O(2, :).', n, m).';
    RGB(:, :, 3) = reshape(O(3, :).', n, m).';
else
    V = [Y2.'; Cb2.'; Cr2.'];
    RGB = (Minv * V).';
end
end
