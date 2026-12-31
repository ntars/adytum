ok1 = abs(secd(60) - 2) < 1e-12 && abs(cscd(30) - 2) < 1e-12 && abs(cotd(45) - 1) < 1e-12;
ok2 = abs(coth(1) - cosh(1)/sinh(1)) < 1e-12;
ok3 = abs(sech(1) - 1/cosh(1)) < 1e-12;
ok4 = abs(csch(1) - 1/sinh(1)) < 1e-12;
ok5 = abs(acot(1) - pi/4) < 1e-12;
ok6 = abs(acot(-1) - 3*pi/4) < 1e-12;
ok7 = abs(acot(0) - pi/2) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7]);
