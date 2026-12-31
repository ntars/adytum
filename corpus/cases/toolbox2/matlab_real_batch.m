ok1 = abs(reallog(exp(1)) - 1) < 1e-12;
ok2 = isnan(reallog(-1)) && isnan(realsqrt(-1));
ok3 = abs(realsqrt(4) - 2) < 1e-12;
ok4 = iscomplex(1 + 1i) && ~iscomplex(1);
result = double([ok1 ok2 ok3 ok4]);
