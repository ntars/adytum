A = [1 2; 3 4];
[U, S, V] = svd(A);
result = norm(U * S * V' - A);
