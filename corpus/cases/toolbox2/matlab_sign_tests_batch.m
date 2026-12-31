ok1 = abs(signtest([1 2 3], [1 2 3]) - 1) < 1e-12;
ok2 = abs(signtest([1 2 3 4 5], zeros(5, 1)) - 0.0625) < 1e-12;
ok3 = abs(signrank([1 2 3], [1 2 3]) - 1) < 1e-12;
p = signrank([1 2 3 4 5], zeros(5, 1));
ok4 = abs(p - 0.04311) < 1e-3;
result = double([ok1 ok2 ok3 ok4]);
