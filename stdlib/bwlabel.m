function [L, num] = bwlabel(BW)
% BWLABEL  4-connected component labelling of a binary image.
[m, n] = size(BW);
L = zeros(m, n);
num = 0;
for i = 1:m
  for j = 1:n
    if BW(i, j) ~= 0 && L(i, j) == 0
      num = num + 1;
      si = i;
      sj = j;
      while ~isempty(si)
        ci = si(end);
        cj = sj(end);
        si(end) = [];
        sj(end) = [];
        if ci >= 1 && ci <= m && cj >= 1 && cj <= n && BW(ci, cj) ~= 0 && L(ci, cj) == 0
          L(ci, cj) = num;
          si(end + 1) = ci - 1;
          sj(end + 1) = cj;
          si(end + 1) = ci + 1;
          sj(end + 1) = cj;
          si(end + 1) = ci;
          sj(end + 1) = cj - 1;
          si(end + 1) = ci;
          sj(end + 1) = cj + 1;
        end
      end
    end
  end
end
end
