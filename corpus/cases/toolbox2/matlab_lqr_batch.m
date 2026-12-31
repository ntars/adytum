X = care(-1, 1, 1, 1);
ok1 = abs(X - (sqrt(2) - 1)) < 1e-12;
ok2 = abs(-2*X - X^2 + 1) < 1e-12;
[K, S, ev] = lqr(-1, 1, 1, 1);
ok3 = abs(K - (sqrt(2) - 1)) < 1e-12;
ok4 = abs(ev + sqrt(2)) < 1e-9;
result = double([ok1 ok2 ok3 ok4]);
