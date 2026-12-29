function C = normxcorr2(T, A)
% NORMXCORR2  Normalised cross-correlation of template T over image A.
T = double(T) - mean(T(:));
[tm, tn] = size(T);
[m, n] = size(A);
C = zeros(m + tm - 1, n + tn - 1);
tnorm = sqrt(sum(T(:) .^ 2));
for i = 1:(m + tm - 1)
  for j = 1:(n + tn - 1)
    acc = 0;
    pnorm = 0;
    for r = 1:tm
      ar = i - tm + r;
      if ar < 1 || ar > m
        continue;
      end
      for c = 1:tn
        ac = j - tn + c;
        if ac < 1 || ac > n
          continue;
        end
        v = double(A(ar, ac));
        acc = acc + v * T(r, c);
        pnorm = pnorm + v * v;
      end
    end
    den = sqrt(pnorm) * tnorm;
    if den > 0
      C(i, j) = acc / den;
    end
  end
end
end
