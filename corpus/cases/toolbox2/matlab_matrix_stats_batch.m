ok1 = isbanded([1 2 0; 3 4 5; 0 6 7], 1, 1) && ~isbanded([1 0 2; 0 1 0; 0 0 1], 0, 0);
ok2 = issymmetric([1 2; 2 3]) && ~issymmetric([1 2; 3 4]);
ok3 = ishermitian([1 2; 2 3]);
ok4 = abs(vecnorm([3 4]) - 5) < 1e-12 && abs(vecnorm([1 2; 3 4], 2, 1) - [3.162277660168379; 4.47213595499958]) < 1e-12;
ok5 = peak2peak([1 5 2]) == 4;
z = standardize([1 2 3]);
ok6 = abs(mean(z)) < 1e-12 && abs(std(z) - 1) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5 ok6]);
