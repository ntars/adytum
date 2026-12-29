function D = dctbasis(n)
% DCTBASIS  Orthonormal DCT-II basis matrix of size n.
D = zeros(n, n);
for k = 0:n - 1
  for i = 0:n - 1
    D(k + 1, i + 1) = cos(pi * (i + 0.5) * k / n);
  end
  if k == 0
    D(k + 1, :) = D(k + 1, :) * sqrt(1 / n);
  else
    D(k + 1, :) = D(k + 1, :) * sqrt(2 / n);
  end
end
end
