ok1 = abs(raylfit([1 2 3]) - sqrt(14/6)) < 1e-12;
[a, b] = betafit([0.2 0.4 0.6]);
ok2 = abs(a - 2) < 1e-12;
ok3 = abs(b - 3) < 1e-12;
result = double([ok1 ok2 ok3]);
