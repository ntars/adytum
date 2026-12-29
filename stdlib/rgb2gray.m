function g = rgb2gray(img)
% RGB2GRAY  Convert an RGB (N x 3) image to grayscale luma.
if size(img, 2) >= 3
  g = 0.2989 * img(:, 1) + 0.5870 * img(:, 2) + 0.1140 * img(:, 3);
else
  g = img;
end
end
