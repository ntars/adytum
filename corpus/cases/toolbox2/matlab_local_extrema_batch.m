A = [1 3 2 4 1];
ok1 = max(abs(double(islocalmax(A)) - [0 1 0 1 0])) == 0;
ok2 = max(abs(double(islocalmin(A)) - [1 0 1 0 1])) == 0;
M = islocalmax([1 2 1; 2 3 2; 1 2 1]);
ok3 = M(2, 2) == 1 && M(1, 1) == 0;
Z = islocalmax([1 1 1]);
ok4 = sum(Z) == 0;
result = double([ok1 ok2 ok3 ok4]);
