A = ones(2, 2, 2);
A(:, :, 2) = 2 * ones(2, 2);
B = eye(2);
C = pagemtimes(A, B);
D = pagemtimes(B, A);
result = [C(1, 1, 1), C(1, 1, 2), D(2, 2, 2), size(C)];
