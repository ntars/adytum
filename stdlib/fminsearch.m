function [x, fval] = fminsearch(fun, x0)
% Simple coordinate descent.
x = x0;
fval = fun(x);
step = 0.5;
for iter = 1:500
  improved = false;
  for j = 1:numel(x)
    for s = [step, -step]
      xt = x;
      xt(j) = xt(j) + s;
      ft = fun(xt);
      if ft < fval
        x = xt; fval = ft; improved = true;
      end
    end
  end
  if ~improved
    step = step / 2;
    if step < 1e-8, break; end
  end
end
end
