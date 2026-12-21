function x = fzero(fun, a, b)
% Bisection on [a b].
fa = fun(a); fb = fun(b);
for iter = 1:100
  m = (a+b)/2; fm = fun(m);
  if abs(fm) < 1e-12 || (b-a) < 1e-12
    x = m; return;
  end
  if fa*fm < 0
    b = m; fb = fm;
  else
    a = m; fa = fm;
  end
end
x = (a+b)/2;
end
