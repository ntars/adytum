ok1 = abs(chebyshevT(2, 0.5) + 0.5) < 1e-12 && abs(chebyshevT(3, 0.5) + 1) < 1e-12;
ok2 = abs(chebyshevU(1, 0.5) - 1) < 1e-12 && abs(chebyshevU(2, 0.5)) < 1e-12;
ok3 = abs(hermite(2, 0.5) + 1) < 1e-12 && abs(hermite(3, 0.5) + 5) < 1e-12;
ok4 = abs(laguerre(2, 0.5) - 0.125) < 1e-12;
ok5 = abs(jacobiP(1, 0, 0, 0.5) - 0.5) < 1e-12 && abs(jacobiP(2, 0, 0, 0.5) + 0.125) < 1e-12;
v = chebyshevT(2, [0 0.5 1]);
ok6 = max(abs(v - [-1 -0.5 1])) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5 ok6]);
