ok1 = abs(reallog(exp(1)) - 1) < 1e-12;
ok2 = false;
try
  reallog(-1);
catch
  try
    realsqrt(-1);
  catch
    ok2 = true;
  end
end
ok3 = abs(realsqrt(4) - 2) < 1e-12;
ok4 = iscomplex(1 + 1i) && ~iscomplex(1);
result = double([ok1 ok2 ok3 ok4]);
