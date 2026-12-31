d = mahal([0 0; 1 0], [0 0; 1 0]);
ok1 = abs(d(1) - sqrt(0.5)) < 1e-12 && abs(d(2) - sqrt(0.5)) < 1e-12;
d2 = mahal([1 0], [0 0; 2 0]);
ok2 = abs(d2) < 1e-12;
d3 = mahal([0 0], [0 0; 2 0]);
ok3 = abs(d3 - sqrt(0.5)) < 1e-12;
result = double([ok1 ok2 ok3]);
