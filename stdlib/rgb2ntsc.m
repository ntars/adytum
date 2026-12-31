function YIQ = rgb2ntsc(RGB)
% RGB2NTSC  Convert RGB values to NTSC YIQ color space.
% Accepts MxNx3 RGB images or Nx3 color lists; uses the standard NTSC
% luminance/chrominance matrix.
M = [0.299 0.587 0.114; 0.595716 -0.274453 -0.321263; 0.211456 -0.522591 0.311135];
D = double(RGB);
if ndims(D) == 3 && size(D, 3) == 3
    [m, n, ~] = size(D);
    V = [reshape(D(:, :, 1).', 1, m*n); reshape(D(:, :, 2).', 1, m*n); reshape(D(:, :, 3).', 1, m*n)];
    O = M * V;
    YIQ = zeros(m, n, 3);
    YIQ(:, :, 1) = reshape(O(1, :).', n, m).';
    YIQ(:, :, 2) = reshape(O(2, :).', n, m).';
    YIQ(:, :, 3) = reshape(O(3, :).', n, m).';
elseif ismatrix(D) && size(D, 2) == 3
    YIQ = D * M.';
else
    error('Adytum:InvalidArgument', 'rgb2ntsc: expected MxNx3 image or Nx3 array');
end
end
