function x = betainv(p, a, b)
% BETAINV  Inverse of the regularised incomplete beta function (Newton).
if p <= 0
  x = 0;
  return;
end
if p >= 1
  x = 1;
  return;
end
x = a / (a + b);
for k = 1:100
  f = betainc(x, a, b) - p;
  if abs(f) < 1e-12
    break;
  end
  d = exp(gammaln(a + b) - gammaln(a) - gammaln(b)) * x^(a - 1) * (1 - x)^(b - 1);
  if d <= 0
    break;
  end
  xn = x - f / d;
  if xn <= 0
    xn = x / 2;
  end
  if xn >= 1
    xn = (1 + x) / 2;
  end
  x = xn;
end
end
