[h1, p1] = vartest([1 2 3 4 5], 1);
ok1 = h1 == 0 && abs(p1 - 0.0809) < 1e-3;
[h2, p2] = vartest2([1 2 3], [2 4 6]);
ok2 = h2 == 0 && abs(p2 - 0.4) < 1e-3;
[h3, p3] = vartest([1 2 3 4 5], 1, 0.2);
ok3 = h3 == 1 && abs(p3 - p1) < 1e-12;
[h4, p4] = vartest2([1 2 3], [2 4 6], 0.5);
ok4 = h4 == 1 && abs(p4 - p2) < 1e-12;
result = double([ok1 ok2 ok3 ok4]);
