function YCbCr = rgb2ycbcr(RGB)
% RGB2YCBCR  Convert RGB (MxNx3 or Nx3/1x3) to YCbCr.
D = double(RGB);
sz = size(D);
if ndims(D) == 3 && sz(3) == 3
    R = D(:, :, 1); G = D(:, :, 2); B = D(:, :, 3);
elseif ismatrix(D) && sz(2) == 3
    R = D(:, 1); G = D(:, 2); B = D(:, 3);
else
    error('Adytum:InvalidArgument', 'rgb2ycbcr: expected MxNx3 or Nx3 RGB input');
end
Y = 16/255 + (65.481 * R + 128.553 * G + 24.966 * B) / 255;
Cb = 128/255 + (-37.797 * R - 74.203 * G + 112.0 * B) / 255;
Cr = 128/255 + (112.0 * R - 93.786 * G - 18.214 * B) / 255;
if ndims(D) == 3
    YCbCr = zeros(sz);
    YCbCr(:, :, 1) = Y; YCbCr(:, :, 2) = Cb; YCbCr(:, :, 3) = Cr;
else
    YCbCr = [Y, Cb, Cr];
end
end
