function out = imcrop(img, rect)
% IMCROP  Crop an image to rect = [xmin ymin width height] (1-based).
if nargin < 2
  rect = [1 1 size(img, 2) - 1 size(img, 1) - 1];
end
x = max(1, round(rect(1)));
y = max(1, round(rect(2)));
w = max(1, round(rect(3)));
h = max(1, round(rect(4)));
r2 = min(size(img, 1), y + h - 1);
c2 = min(size(img, 2), x + w - 1);
if numel(size(img)) >= 3
    out = img(y:r2, x:c2, 1:size(img, 3));
else
    out = img(y:r2, x:c2);
end
end
