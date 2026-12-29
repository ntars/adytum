A = [4 2; 2 5]; R = chol(A); [Q, R2] = qr(A); result = [round(R(1, 1) * 1e4) / 1e4, size(Q, 1), size(R2, 2)];
