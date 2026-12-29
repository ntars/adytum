function out = histeq(img, n)
% HISTEQ  Histogram equalisation of an intensity image.
if nargin < 2
  n = 64;
end
mn = min(img(:));
mx = max(img(:));
if mx == mn
  out = zeros(size(img));
  return;
end
q = floor((img - mn) / (mx - mn) * (n - 1) + 0.5);
out = zeros(size(img));
for k = 1:numel(img)
  out(k) = (sum(q(:) <= q(k)) - 1) / (numel(img) - 1);
end
end
