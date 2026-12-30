P = [1 1 0; 0 1 1; 1 0 1];
A = P * diag([1 2 3]) * inv(P);
result = sort(real(eig(A)))';
