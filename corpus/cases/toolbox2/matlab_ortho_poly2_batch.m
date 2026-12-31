ok1 = abs(gegenbauerC(2, 1, 0.5) - 0) < 1e-12 && abs(gegenbauerC(1, 2, 0.5) - 2) < 1e-12;
ok2 = abs(associatedLaguerre(1, 1, 0.5) - 1.5) < 1e-12;
ok3 = abs(associatedLaguerre(2, 0, 0.5) - 0.125) < 1e-12;
ok4 = abs(associatedLaguerre(2, 1, 1) - 0.5) < 1e-12;
result = double([ok1 ok2 ok3 ok4]);
