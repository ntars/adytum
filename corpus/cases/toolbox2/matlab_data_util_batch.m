ok1 = max(abs(mapminmax([1 2 3]) - [-1 0 1])) < 1e-12;
ok2 = max(abs(mapminmax([1 2 3], 0, 1) - [0 0.5 1])) < 1e-12;
ok3 = max(abs(mapstd([1 2 3]) - [-1 0 1])) < 1e-12;
C = crosstab([1 1 2], [1 2 2]);
ok4 = C(1, 1) == 1 && C(1, 2) == 1 && C(2, 1) == 0 && C(2, 2) == 1;
T = tabulate([1 1 2 3 3 3]);
ok5 = T(1, 1) == 1 && T(1, 2) == 2 && abs(T(1, 3) - 100/3) < 1e-9 && T(3, 2) == 3;
result = double([ok1 ok2 ok3 ok4 ok5]);
