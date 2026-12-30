function r = roots(p)
% ROOTS  Roots of polynomial p (descending powers): companion eigenvalues
% plus Newton polishing; conjugate pairs kept exact for real coefficients.
p = p(:)';
n = numel(p);
while n > 1 && p(1) == 0
  p = p(2:end);
  n = n - 1;
end
if n <= 1
  r = zeros(0, 1);
  return;
end
if any(~isfinite(p))
  r = NaN(n - 1, 1);
  return;
end
c = p(2:end) / p(1);
if n == 2
  r = -c(1);
  return;
end
A = diag(ones(1, n - 2), -1);
A(1, :) = -c;
r = eig(A);
r = r(:);
m = numel(p);
for k = 1:numel(r)
  x = r(k);
  prev = inf;
  for it = 1:3
    val = p(1);
    for j = 2:m
      val = val * x + p(j);
    end
    dval = (m - 1) * p(1);
    for j = 2:(m - 1)
      dval = dval * x + (m - j) * p(j);
    end
    if dval == 0
      break;
    end
    dx = val / dval;
    if ~isfinite(dx) || abs(dx) >= prev
      break;
    end
    prev = abs(dx);
    x = x - dx;
    if abs(dx) < 1e-15
      break;
    end
  end
  r(k) = x;
end
if all(imag(p) == 0)
  for k = 1:numel(r)
    if abs(imag(r(k))) < 1e-14
      r(k) = real(r(k));
    end
  end
  for k = 1:numel(r)
    if imag(r(k)) > 1e-14
      best = 0;
      bd = inf;
      for j = 1:numel(r)
        if imag(r(j)) < -1e-14
          dd = abs(r(j) - conj(r(k)));
          if dd < bd
            bd = dd;
            best = j;
          end
        end
      end
      if best > 0
        r(best) = conj(r(k));
      end
    end
  end
end
end
