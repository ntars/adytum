A = zeros(3, 3);
BW = false(3, 3); BW(2, 2) = true;
B = imoverlay(A, BW, [1 0 0]);
ok1 = B(2, 2, 1) == 1 && B(2, 2, 2) == 0 && B(2, 2, 3) == 0;
ok2 = B(1, 1, 1) == 0;
C = imfuse(2 * ones(2, 2), 4 * ones(2, 2));
ok3 = abs(C(1, 1) - 3) < 1e-12;
result = double([ok1 ok2 ok3]);
