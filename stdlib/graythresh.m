function t = graythresh(img)
% GRAYTHRESH  Otsu threshold of an intensity image, normalised to [0, 1].
x = double(img(:));
mn = min(x);
mx = max(x);
if mx == mn
  t = 0;
  return;
end
x = (x - mn) / (mx - mn);
best = 0;
bestvar = -1;
for k = 1:256
  thr = (k - 0.5) / 256;
  w0 = mean(x <= thr);
  w1 = 1 - w0;
  if w0 == 0 || w1 == 0
    continue;
  end
  m0 = mean(x(x <= thr));
  m1 = mean(x(x > thr));
  v = w0 * w1 * (m0 - m1)^2;
  if v > bestvar
    bestvar = v;
    best = thr;
  end
end
t = best;
end
