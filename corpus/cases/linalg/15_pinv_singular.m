A = [1 2; 2 4];
P = pinv(A);
result = norm(A * P * A - A);
