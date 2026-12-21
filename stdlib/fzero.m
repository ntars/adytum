function x = fzero(fun, a, b)
% Bisection on [a b]; also accepts a two-element interval vector x0 = [a b].
if nargin == 2 && numel(a) == 2
  interval = a;
  a = interval(1);
  b = interval(2);
end
fa = fun(a);
for iter = 1:100
  m = (a+b)/2;
  fm = fun(m);
  if abs(fm) < 1e-12 || (b-a) < 1e-12
    x = m;
    return;
  end
  if fa*fm < 0
    b = m;
  else
    a = m;
    fa = fm;
  end
end
x = (a+b)/2;
end
