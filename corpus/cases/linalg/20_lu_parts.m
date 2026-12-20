A = [4 3; 6 3];
[L, U, P] = lu(A);
result = norm(L * U - P * A);
