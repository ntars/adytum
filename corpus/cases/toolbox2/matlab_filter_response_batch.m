h = impz(1, [1 -0.5], 3);
ok1 = max(abs(h - [1 0.5 0.25])) < 1e-12;
s = stepz(1, [1 -0.5], 3);
ok2 = max(abs(s - [1 1.5 1.75])) < 1e-12;
h5 = impz(1, [1 -0.5], 5);
ok3 = numel(h5) == 5 && abs(h5(4) - 0.125) < 1e-12 && abs(h5(5) - 0.0625) < 1e-12;
s2 = stepz(1, [1 -0.5]);
ok4 = numel(s2) == 20;
result = double([ok1 ok2 ok3 ok4]);
