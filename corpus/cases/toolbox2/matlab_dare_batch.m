X = dare(1, 1, 1, 1);
ok1 = abs(X - (1 + sqrt(5))/2) < 1e-10;
K = dlqr(1, 1, 1, 1);
ok2 = abs(K - 0.61803398875) < 1e-10;
[Kf, P] = lqe(-1, 1, 1, 1, 1);
ok3 = abs(Kf - (sqrt(2) - 1)) < 1e-10;
ok4 = abs(P - (sqrt(2) - 1)) < 1e-10;
result = double([ok1 ok2 ok3 ok4]);
