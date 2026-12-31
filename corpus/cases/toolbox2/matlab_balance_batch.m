A = [1 100; 0.01 1];
[T, B] = balance(A);
ok1 = norm(inv(T) * A * T - B) < 1e-12;
ok2 = T(1, 2) == 0 && T(2, 1) == 0 && T(1, 1) > 0 && T(2, 2) > 0;
A2 = [1 2; 3 4];
[T2, B2] = balance(A2);
ok3 = norm(inv(T2) * A2 * T2 - B2) < 1e-12;
result = double([ok1 ok2 ok3]);
