function out = edge(img)
% EDGE  Sobel gradient-magnitude edge map (threshold 0.15).
[m, n] = size(img);
out = zeros(m, n);
for i = 2:m - 1
  for j = 2:n - 1
    gx = (img(i - 1, j + 1) + 2 * img(i, j + 1) + img(i + 1, j + 1)) - (img(i - 1, j - 1) + 2 * img(i, j - 1) + img(i + 1, j - 1));
    gy = (img(i + 1, j - 1) + 2 * img(i + 1, j) + img(i + 1, j + 1)) - (img(i - 1, j - 1) + 2 * img(i - 1, j) + img(i - 1, j + 1));
    out(i, j) = double(sqrt(gx^2 + gy^2) > 0.15);
  end
end
end
