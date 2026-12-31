H0 = freqs([1], [1 1], 0);
ok1 = abs(abs(H0) - 1) < 1e-12;
H1 = freqs([1], [1 1], 1);
ok2 = abs(abs(H1) - 1/sqrt(2)) < 1e-12;
ok3 = abs(angle(H1) * 180 / pi + 45) < 1e-9;
result = double([ok1 ok2 ok3]);
