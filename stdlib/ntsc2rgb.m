function RGB = ntsc2rgb(YIQ)
% NTSC2RGB  Convert NTSC YIQ values to RGB color space.
% Accepts MxNx3 YIQ images or Nx3 color lists; inverse of rgb2ntsc.
M = [0.299 0.587 0.114; 0.595716 -0.274453 -0.321263; 0.211456 -0.522591 0.311135];
Minv = inv(M);
D = double(YIQ);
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
    error('Adytum:InvalidArgument', 'ntsc2rgb: expected MxNx3 image or Nx3 array');
end
end
