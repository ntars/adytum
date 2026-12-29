function idx = knnsearch(X, Y)
% KNNSEARCH  Index of the nearest row of X for every row of Y (k = 1).
n = size(X, 1);
m = size(Y, 1);
idx = zeros(m, 1);
for i = 1:m
  best = 0;
  bd = inf;
  for j = 1:n
    d = sum((X(j, :) - Y(i, :)) .^ 2);
    if d < bd
      bd = d;
      best = j;
    end
  end
  idx(i) = best;
end
end
