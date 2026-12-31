ok1 = abs(quadgk(@(x) x.^2, 0, 1) - 1/3) < 1e-9;
ok2 = abs(quadv(@(x) x.^2, 0, 1) - 1/3) < 1e-9;
ok3 = abs(quadgk(@(x) sin(x), 0, pi) - 2) < 1e-9;
ok4 = abs(nanprod([1 NaN 3]) - 3) < 1e-12 && abs(nanprod([2 4])) - 8 < 1e-12;
result = double([ok1 ok2 ok3 ok4]);
