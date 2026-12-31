function YCbCr = rgb2ycbcr(RGB)
% RGB2YCBGR  Convert RGB image to YCbCr color space.
if ndims(RGB) ~= 3 || size(RGB, 3) ~= 3
    error('Adytum:InvalidArgument', 'rgb2ycbcr: expected MxNx3 RGB image');
end
R = double(RGB(:, :, 1)); G = double(RGB(:, :, 2)); B = double(RGB(:, :, 3));
Y = 16/255 + (65.481 * R + 128.553 * G + 24.966 * B) / 255;
Cb = 128/255 + (-37.797 * R - 74.203 * G + 112.0 * B) / 255;
Cr = 128/255 + (112.0 * R - 93.786 * G - 18.214 * B) / 255;
YCbCr = zeros(size(RGB));
YCbCr(:, :, 1) = Y;
YCbCr(:, :, 2) = Cb;
YCbCr(:, :, 3) = Cr;
end
