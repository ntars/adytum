function [x, fval] = fminbnd(fun, a, b)
% Golden-section search on [a b].
gr = (sqrt(5) - 1) / 2;
c = b - gr * (b - a);
d = a + gr * (b - a);
fc = fun(c);
fd = fun(d);
for iter = 1:200
  if fc < fd
    b = d; d = c; fd = fc;
    c = b - gr * (b - a);
    fc = fun(c);
  else
    a = c; c = d; fc = fd;
    d = a + gr * (b - a);
    fd = fun(d);
  end
  if (b - a) < 1e-12
    break;
  end
end
x = (a + b) / 2;
fval = fun(x);
end
