ok1 = lambertw(0) == 0;
ok2 = abs(lambertw(1) - 0.5671432904097838) < 1e-10;
ok3 = abs(lambertw(-exp(-1)) - (-1)) < 1e-10;
ok4 = abs(lambertw(-1, -exp(-1)) - (-1)) < 1e-10;
result = double([ok1 ok2 ok3 ok4]);
