s1 = series(tf(1, [1 1]), tf(1, [1 0]));
ok1 = max(abs(s1.Num - 1)) < 1e-12 && max(abs(s1.Den - [1 1 0])) < 1e-12;
s2 = parallel(tf(1, [1 1]), tf(1, [1 2]));
ok2 = max(abs(s2.Num - [2 3])) < 1e-12;
ok3 = max(abs(s2.Den - [1 3 2])) < 1e-12;
result = double([ok1 ok2 ok3]);
