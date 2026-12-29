function out = imresize(img, scale)
% IMRESIZE  Nearest-neighbour image resize by scale factor.
if nargin < 2
  scale = 0.5;
end
[m, n] = size(img);
m2 = max(1, round(m * scale));
n2 = max(1, round(n * scale));
r = min(m, max(1, round(((1:m2) - 0.5) / scale + 0.5)));
c = min(n, max(1, round(((1:n2) - 0.5) / scale + 0.5)));
out = img(r, c);
end
