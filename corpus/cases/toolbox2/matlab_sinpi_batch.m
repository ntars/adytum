ok1 = sinpi(1) == 0 && abs(sinpi(0.5) - 1) < 1e-12;
ok2 = cospi(1) == -1 && abs(cospi(0.5)) < 1e-12;
ok3 = abs(tanpi(0.25) - 1) < 1e-12;
ok4 = realpow(-2, 2) == 4 && isnan(realpow(-2, 0.5));
result = double([ok1 ok2 ok3 ok4]);
