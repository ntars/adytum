function stats = regionprops(L)
% REGIONPROPS  Basic region statistics: Area and Centroid per label.
n = max(L(:));
areas = zeros(1, n);
cents = zeros(n, 2);
for k = 1:n
  [r, c] = find(L == k);
  areas(k) = numel(r);
  if ~isempty(r)
    cents(k, :) = [mean(c) mean(r)];
  end
end
stats = struct('Area', areas, 'Centroid', cents);
end
