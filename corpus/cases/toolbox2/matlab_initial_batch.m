sys = ss(-1, 1, 1, 0);
[y, t] = initial(sys, 2);
ok1 = abs(y(1) - 2) < 1e-12;
ok2 = abs(y(11) - 2*exp(-1)) < 1e-9;
ok3 = numel(y) == 101 && abs(t(11) - 1) < 1e-12;
result = double([ok1 ok2 ok3]);
