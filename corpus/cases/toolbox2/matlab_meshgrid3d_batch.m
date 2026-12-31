[X, Y, Z] = meshgrid(1:3, 1:2, 1:4);
ok1 = size(X, 1) == 2 && size(X, 2) == 3 && size(X, 3) == 4;
ok2 = size(Y, 3) == 4 && size(Z, 3) == 4;
ok3 = X(1, 2, 3) == 2;
ok4 = Y(2, 3, 4) == 2 && Z(1, 1, 4) == 4;
[A, B] = meshgrid(1:3, 1:2);
ok5 = size(A, 1) == 2 && size(A, 2) == 3 && A(2, 3) == 3 && B(2, 3) == 2;
result = double([ok1 ok2 ok3 ok4 ok5]);
