function out = imrotate(img, ang)
% IMROTATE  Nearest-neighbour image rotation by ang degrees (same size).
[m, n] = size(img);
a = ang * pi / 180;
ca = cos(a);
sa = sin(a);
out = zeros(m, n);
cy = (m + 1) / 2;
cx = (n + 1) / 2;
for i = 1:m
  for j = 1:n
    dy = i - cy;
    dx = j - cx;
    ii = round(dy * ca + dx * sa + cy);
    jj = round(-dy * sa + dx * ca + cx);
    if ii >= 1 && ii <= m && jj >= 1 && jj <= n
      out(i, j) = img(ii, jj);
    end
  end
end
end
