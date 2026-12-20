A = [1 2; 3 4];
[Q, R] = qr(A);
result = Q' * Q;
