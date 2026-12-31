function g = rgb2gray(img)
% RGB2GRAY  Convert an RGB image (MxNx3 or Nx3) to grayscale luma.
if ndims(img) == 3 && size(img, 3) == 3
    g = 0.2989 * img(:, :, 1) + 0.5870 * img(:, :, 2) + 0.1140 * img(:, :, 3);
elseif size(img, 2) == 3
    g = 0.2989 * img(:, 1) + 0.5870 * img(:, 2) + 0.1140 * img(:, 3);
else
    g = img;
end
end
